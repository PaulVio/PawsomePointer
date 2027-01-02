//! paw-studio: checks and previews characters. It is not part of the app that runs all day.
mod picture;

use picture::Picture;
use paw_core::brain::{Brain, Button, Frame};
use paw_core::math::{smooth, v2, V2};
use paw_core::motion::{gait_stride, pose, Act};
use paw_core::pack::Character;
use paw_core::raster::{render, View};
use paw_core::rig::{build, room, Room};
use paw_core::{random, shelf};
use std::f32::consts::TAU;
use std::{env, fs, process::ExitCode, time::{Instant, SystemTime, UNIX_EPOCH}};

const PAPER: u32 = 0xFFF4F1EC;
const NIGHT: u32 = 0xFF1F2329;
const HELP: &str = "paw-studio check FILE...          checks character files
paw-studio random [--seed N] OUT.toml  rolls a character into a file (the same number gives the same one)
paw-studio preview FILE OUT.png   one picture to judge the looks by: 8 directions, the main poses, and real size
paw-studio install [--replace] FILE...  puts it in the characters folder; an app that is running notices by itself
paw-studio sheet FILE OUT.png     every pose in 8 directions, on light and dark, with real size
paw-studio anim FILE OUT.png      every pose moving (APNG)
paw-studio lineup OUT.png FILE... several characters in one picture
paw-studio frames FILE ACT OUT.png  one pose picture by picture, 8 directions (Walk, Run, TapLeft and so on)
paw-studio loop FILE ACT OUT.png    one pose moving over and over, 8 directions (APNG)
paw-studio follow FILE FROM_X FROM_Y OUT.png [TOP]  runs to the pointer (from there, seen from the pointer), stops, and taps left and right, picture by picture
                                  TOP = how many units the pointer is below the top of the screen
paw-studio play FILE drag|scroll|stroke|shake OUT.png  dragging, the wheel, gentle or hard shaking, picture by picture
paw-studio bench FILE             time to draw one picture";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let done = match args[..] {
        ["check", ref files @ ..] if !files.is_empty() => files.iter().try_for_each(|f| check(f)),
        ["random", ref a @ ..] => match *a { [out] => Some((SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |t| t.as_secs()), out)), ["--seed", n, out] => n.parse().ok().map(|n| (n, out)), _ => None }
            .ok_or_else(|| HELP.to_string()).and_then(|(seed, out)| { fs::write(out, random::character(seed)).map_err(|e| format!("{out}: {e}"))?; println!("{out}: seed {seed}"); check(out)?; println!("not on the screen yet: paw-studio install {out}, then pick it in the menu"); Ok(()) }),
        ["install", "--replace", ref files @ ..] if !files.is_empty() => files.iter().try_for_each(|f| install(f, true)),
        ["install", ref files @ ..] if !files.is_empty() => files.iter().try_for_each(|f| install(f, false)),
        ["preview", file, out] => load(file).and_then(|c| preview(&c).save(out)),
        ["sheet", file, out] => load(file).and_then(|c| sheet(&c).save(out)),
        ["anim", file, out] => load(file).and_then(|c| anim(&c, out)),
        ["lineup", out, ref files @ ..] if !files.is_empty() => files.iter().map(|f| load(f)).collect::<Result<Vec<_>, _>>().and_then(|c| lineup(&c).save(out)),
        ["frames", file, act, out] => load(file).and_then(|c| frames(&c, act)?.save(out)),
        ["loop", file, act, out] => load(file).and_then(|c| turntable(&c, act, out)),
        ["follow", file, x, y, out, ref top @ ..] if top.len() < 2 => load(file).and_then(|c| {
            let n = |s: &str| s.parse::<f32>().map_err(|_| format!("{s}: not a number"));
            follow(&c, v2(n(x)?, n(y)?), top.first().map(|t| n(t)).transpose()?).save(out)
        }),
        ["play", file, what, out] => load(file).and_then(|c| play(&c, what)?.save(out)),
        ["bench", file] => load(file).map(|c| bench(&c)),
        _ => { eprintln!("{HELP}"); return ExitCode::from(2); }
    };
    match done { Ok(()) => ExitCode::SUCCESS, Err(e) => { eprintln!("{e}"); ExitCode::FAILURE } }
}

fn load(file: &str) -> Result<Character, String> {
    let text = fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
    Character::parse(&text).map_err(|e| format!("{file}:\n{e}"))
}
fn check(file: &str) -> Result<(), String> {
    let c = load(file)?;
    for w in c.warnings() { println!("{file}: warning: {w}"); }
    println!("{file}: ok ({})", c.name_en.as_ref().unwrap_or(&c.name));
    Ok(())
}

/// Checks the file and copies it to where the program looks for characters.
fn install(file: &str, replace: bool) -> Result<(), String> {
    check(file)?;
    let exe = env::current_exe().map_err(|e| e.to_string())?;
    let folder = shelf::folder(&exe);
    let text = fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
    let to = shelf::install(&text, &folder, replace).map_err(|e| if replace { e } else { format!("{e}\n(--replace puts this one in its place)") })?;
    println!("installed: {}", to.display());
    Ok(())
}

/// Everything needed to judge the looks, in one picture that is not scaled down when an AI or a person opens it.
fn preview(c: &Character) -> Picture {
    let shot = Shot::of(std::slice::from_ref(c));
    let (big, small) = (300, (shot.units * 128.0 / 150.0).round() as usize);
    let acts = [Act::Idle, Act::Run, Act::Sit, Act::TapRight, Act::Roll, Act::Stretch, Act::Sleep, Act::Hold];
    let wide = (big * 4).max(small * acts.len());
    let mut out = Picture::new(wide, big * 4 + small * 2, PAPER);
    for k in 0..8 { out.put(&cell(c, shot, Act::Idle, 0.4, (k as f32 - 2.0) / 8.0 * TAU, big), k % 4 * big, k / 4 * big); }
    out.fill(big * 2, big * 2, big * 2, big * 2, NIGHT);
    let moves = [(Act::Run, -0.3), (Act::Sit, -1.0), (Act::TapLeft, -0.65), (Act::Sleep, -1.0), (Act::Hold, -0.65), (Act::Purr, -1.2), (Act::Dizzy, -1.0), (Act::Walk, -2.4)];
    for (i, (act, h)) in moves.into_iter().enumerate() { out.put(&cell(c, shot, act, moment(act), h, big), i % 4 * big, (2 + i / 4) * big); }
    // As large as on the screen.
    let y = big * 4;
    out.fill(0, y + small, wide, small, NIGHT);
    for line in 0..2 { for (i, act) in acts.into_iter().enumerate() {
        out.put(&cell(c, shot, act, moment(act), if i % 2 == 0 { -0.65 } else { -2.5 }, small), i * small, y + line * small);
    } }
    out
}

/// What a square cell shows: how many units across, and where the ground between the paws is. Long ears need more.
#[derive(Clone, Copy)]
struct Shot { units: f32, origin: V2 }
impl Shot {
    fn of(all: &[Character]) -> Shot {
        let r = all.iter().map(room).reduce(|a, b| Room { w: a.w.max(b.w), h: a.h.max(b.h), origin: v2(0.0, a.origin.y.max(b.origin.y)) }).unwrap();
        let units = r.w.max(r.h);
        Shot { units, origin: v2(units / 2.0, r.origin.y + (units - r.h) / 2.0) }
    }
}

/// One drawing in a square cell of `size` pixels.
fn cell(c: &Character, shot: Shot, act: Act, t: f32, heading: f32, size: usize) -> Picture {
    let mut p = Picture::new(size, size, 0);
    render(&build(c, &pose(act, t, c.motion.bounce), heading), View { scale: size as f32 / shot.units, origin: shot.origin }, &mut p.px, size, size);
    p
}
/// The most telling moment of each move.
fn moment(act: Act) -> f32 { act.length() * match act { Act::TapLeft | Act::TapRight => 0.24, Act::Stretch => 0.45, Act::Run => 0.55, Act::TapBoth | Act::Roll => 0.35, Act::Dizzy => 0.5, _ => 0.2 } }

fn sheet(c: &Character) -> Picture {
    let shot = Shot::of(std::slice::from_ref(c));
    let (big, small) = (248, 96);
    let mut out = Picture::new(big * 8, big * Act::ALL.len() + small * 2 * 2, PAPER);
    for (row, act) in Act::ALL.into_iter().enumerate() {
        if row % 2 == 1 { out.fill(0, row * big, big * 8, big, NIGHT); }
        for k in 0..8 { out.put(&cell(c, shot, act, moment(act), k as f32 / 8.0 * TAU, big), k * big, row * big); }
    }
    let y = big * Act::ALL.len();
    out.fill(0, y + small * 2, big * 8, small * 2, NIGHT);
    for line in 0..2 { for (i, act) in Act::ALL.into_iter().enumerate() { for (j, h) in [-0.75, -2.4f32].into_iter().enumerate() {
        out.put(&cell(c, shot, act, moment(act), h, small), (i * 2 + j) % 20 * small, y + (line * 2 + (i * 2 + j) / 20) * small);
    } } }
    out
}

/// One column per character: a few telling poses, light above and dark below.
fn lineup(all: &[Character]) -> Picture {
    let (size, shot) = (260, Shot::of(all));
    let shots = [(Act::Idle, -0.8), (Act::Walk, -0.2), (Act::Sit, -1.3), (Act::Sleep, -2.3)];
    let mut out = Picture::new(size * all.len(), size * shots.len(), PAPER);
    out.fill(0, size * 2, out.w, size * 2, NIGHT);
    for (x, c) in all.iter().enumerate() { for (y, (act, h)) in shots.into_iter().enumerate() { out.put(&cell(c, shot, act, moment(act), h, size), x * size, y * size); } }
    out
}

fn named(act: &str) -> Result<Act, String> { Act::ALL.into_iter().find(|a| format!("{a:?}").eq_ignore_ascii_case(act)).ok_or(format!("no move called {act}")) }

/// One move at its real speed in eight directions, a single round that repeats without a jump.
fn turntable(c: &Character, act: &str, file: &str) -> Result<(), String> {
    let act = named(act)?;
    let (size, fps, shot) = (220, 50.0, Shot::of(std::slice::from_ref(c)));
    let n = (act.length() * fps).round() as usize;
    let frames: Vec<Picture> = (0..n).map(|i| {
        let mut out = Picture::new(size * 4, size * 2, PAPER);
        for k in 0..8 { out.put(&cell(c, shot, act, act.length() * i as f32 / n as f32, k as f32 / 8.0 * TAU, size), k % 4 * size, k / 4 * size); }
        out
    }).collect();
    picture::save_animation(&frames, fps as u16, file)
}

/// One move, frame by frame from left to right, one row per direction. This is where stray legs show up.
fn frames(c: &Character, act: &str) -> Result<Picture, String> {
    let act = named(act)?;
    let (size, n, shot) = (190, 8, Shot::of(std::slice::from_ref(c)));
    let mut out = Picture::new(size * n, size * 8, PAPER);
    for k in 0..8 { for i in 0..n { out.put(&cell(c, shot, act, act.length() * i as f32 / n as f32, k as f32 / 8.0 * TAU, size), i * size, k * size); } }
    Ok(out)
}

/// The cat coming to a pointer that stands still, then a left and a right tap, 30 pictures a second.
/// The pointer is drawn as a dark cross with its hot spot in the middle.
fn follow(c: &Character, from: V2, top: Option<f32>) -> Picture {
    let scale = 200.0 / 150.0;
    let mut b = Brain::new(from * scale, scale, c);
    b.screen = top.map(|t| (v2(-900.0, -t * scale), v2(900.0, 900.0)));
    let shots = (0..63 * 3).filter_map(|i| {
        if i == 100 { b.click(Button::Left); }
        if i == 142 { b.click(Button::Right); }
        let f = b.tick(1.0 / 90.0, v2(0.0, 0.0));
        (i % 3 == 0).then_some((f, v2(0.0, 0.0)))
    }).collect::<Vec<_>>();
    film(c, &shots)
}

fn play(c: &Character, what: &str) -> Result<Picture, String> {
    let scale = 200.0 / 150.0;
    let mut b = Brain::new(v2(-40.0, 10.0), scale, c);
    for _ in 0..90 { b.tick(1.0 / 60.0, v2(0.0, 0.0)); }
    let (secs, every) = match what { "drag" => (1.9, 3), "scroll" => (1.0, 2), "stroke" => (2.2, 4), "shake" => (4.4, 7), _ => return Err(HELP.into()) };
    if what == "drag" { b.click(Button::Left); b.press(true); }
    let shots = (0..(secs * 90.0) as i32).filter_map(|i| {
        let t = i as f32 / 90.0;
        let p = match what {
            // To the right, a stop, back to the left and up, then let go.
            "drag" => { if i == 130 { b.press(false); } v2(520.0 * smooth(0.1, 0.6, t) - 420.0 * smooth(0.8, 1.2, t), -90.0 * smooth(0.8, 1.2, t)) }
            "scroll" => { if i == 6 || i == 14 { b.scroll(false); } v2(0.0, 0.0) }
            "stroke" => v2((t * 3.0 * TAU).sin() * 70.0 * f32::from(t < 1.0), 0.0),
            _ => v2((t * 5.0 * TAU).sin() * 300.0 * f32::from(t < 0.8), 0.0),
        };
        let f = b.tick(1.0 / 90.0, p);
        (i % every == 0).then_some((f, p))
    }).collect::<Vec<_>>();
    Ok(film(c, &shots))
}

/// Every moment in a cell of its own around the cat, with a cross where the pointer is.
fn film(c: &Character, shots: &[(Frame, V2)]) -> Picture {
    let (size, across, scale) = (200usize, 9usize, 200.0 / 150.0);
    let mut all = Picture::new(size * across, size * shots.len().div_ceil(across), PAPER);
    for (i, (f, pointer)) in shots.iter().enumerate() {
        let mut p = Picture::new(size, size, 0);
        let origin = v2(75.0, 36.0);
        render(&build(c, &f.pose, f.heading), View { scale, origin }, &mut p.px, size, size);
        let mut cell = Picture::new(size, size, if i / across % 2 == 0 { PAPER } else { 0xFFE6E2DA });
        cell.put(&p, 0, 0);
        let (x, y) = (origin.x * scale + pointer.x - f.at.x, size as f32 - origin.y * scale + pointer.y - f.at.y);
        if (8.0..192.0).contains(&x) && (8.0..192.0).contains(&y) {
            let (x, y) = (x.round() as usize, y.round() as usize);
            cell.fill(x - 6, y, 13, 1, 0xFF0000FF);
            cell.fill(x, y - 6, 1, 13, 0xFF0000FF);
        }
        all.put(&cell, i % across * size, i / across * size);
    }
    all
}

fn anim(c: &Character, file: &str) -> Result<(), String> {
    let (size, fps, seconds, shot) = (170, 24.0, 4.0, Shot::of(std::slice::from_ref(c)));
    let frames: Vec<Picture> = (0..(fps * seconds) as usize).map(|f| {
        let t = f as f32 / fps;
        let across = 5;
        let mut out = Picture::new(size * across, size * Act::ALL.len().div_ceil(across), PAPER);
        out.fill(0, size, size * across, size, NIGHT);
        for (i, act) in Act::ALL.into_iter().enumerate() {
            let t = if act.loops() { t } else { t % (act.length() + 0.4) };
            let heading = if gait_stride(act) > 0.0 { -0.35 } else { -0.8 };
            out.put(&cell(c, shot, act, t, heading, size), i % across * size, i / across * size);
        }
        out
    }).collect();
    picture::save_animation(&frames, fps as u16, file)
}

fn bench(c: &Character) {
    for size in [96, 128, 192, 256] {
        let mut px = vec![0; size * size];
        let (n, start) = (400, Instant::now());
        for i in 0..n {
            let act = Act::ALL[i % Act::ALL.len()];
            render(&build(c, &pose(act, i as f32 * 0.013, 1.0), i as f32 * 0.37), View { scale: size as f32 / 150.0, origin: v2(75.0, 36.0) }, &mut px, size, size);
        }
        println!("{size} px: {:.3} ms/frame", start.elapsed().as_secs_f64() * 1000.0 / n as f64);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use paw_core::pack::EarShape;

    /// Files know nothing of colours that are multiplied beforehand.
    fn plain(p: &Picture) -> Picture {
        let one = |p: u32| { let a = p >> 24; if a == 0 { 0 } else { a << 24 | [16, 8, 0].into_iter().map(|s| (((p >> s & 255) * 255 + a / 2) / a).min(255) << s).sum::<u32>() } };
        Picture { w: p.w, h: p.h, px: p.px.iter().map(|p| one(*p)).collect() }
    }
    fn png(p: &Picture) -> Vec<u8> {
        let file = env::temp_dir().join(format!("paw-icon-{}.png", std::process::id()));
        plain(p).save(file.to_str().unwrap()).unwrap();
        let all = fs::read(&file).unwrap();
        fs::remove_file(file).unwrap();
        all
    }
    /// The way a small picture is kept in an icon: a header, the rows from below, and a mask that says nothing.
    fn bmp(p: &Picture) -> Vec<u8> {
        let mut all: Vec<u8> = [40, p.w as u32, 2 * p.h as u32, 32 << 16 | 1, 0, 0, 0, 0, 0, 0].into_iter().flat_map(u32::to_le_bytes).collect();
        for row in plain(p).px.chunks(p.w).rev() { all.extend(row.iter().flat_map(|p| p.to_le_bytes())); }
        all.resize(all.len() + p.w.div_ceil(32) * 4 * p.h, 0);
        all
    }
    /// The same face as in the corner of the screen, and Som on his plank for the installer. Run it when his looks have changed.
    #[test]
    #[ignore = "writes app/icon.ico and the pictures of tools/setup"]
    fn make_the_icon() {
        let c = shelf::find("som", None).unwrap().0;
        let face = |n: usize| { let mut p = Picture::new(n, n, 0); let mut s = build(&c, &pose(Act::Idle, 0.0, 1.0), -TAU / 4.0); s.shadows.clear(); render(&s, View { scale: n as f32 / 74.0, origin: v2(37.0, -15.0) }, &mut p.px, n, n); p };
        let all: Vec<(usize, Vec<u8>)> = [16, 20, 24, 32, 40, 48, 64, 256].into_iter().map(|n| (n, if n < 40 { bmp(&face(n)) } else { png(&face(n)) })).collect();
        let mut ico: Vec<u8> = [0, 1, all.len() as u16].into_iter().flat_map(u16::to_le_bytes).collect();
        let mut at = 6 + 16 * all.len() as u32;
        for (n, p) in &all { ico.extend([*n as u8, *n as u8, 0, 0, 1, 0, 32, 0]); for v in [p.len() as u32, at] { ico.extend(v.to_le_bytes()); } at += p.len() as u32; }
        for (_, p) in &all { ico.extend(p); }
        fs::write("../app/icon.ico", ico).unwrap();
        // As large as they are shown where Windows enlarges by two.
        fs::write("../tools/setup/small.png", png(&face(116))).unwrap();
        let (w, h, plank) = (328, 628, 430);
        let mut side = Picture::new(w, h, 0xFFCF_E5F5);
        side.fill(0, plank, w, h - plank, 0xFFEE_F3F9);
        side.fill(0, plank, w, 14, 0xFFE5_BE8A);
        side.fill(0, plank + 14, w, 8, 0xFFCF_A36B);
        let mut som = Picture::new(w, h, 0);
        render(&build(&c, &pose(Act::Idle, Act::Idle.length() * 0.1, c.motion.bounce), -TAU / 4.0), View { scale: 2.1, origin: v2(w as f32 / 4.2, (h - plank) as f32 / 2.1) }, &mut som.px, w, h);
        side.put(&som, 0, 0);
        side.save("../tools/setup/side.png").unwrap();
    }

    #[test]
    fn long_ears_are_not_cut_off_in_a_picture() {
        let mut c = shelf::find("som", None).unwrap().0;
        (c.ears.shape, c.ears.size) = (EarShape::Long, 1.2);
        let shot = Shot::of(std::slice::from_ref(&c));
        for act in Act::ALL { for k in 0..8 {
            let p = cell(&c, shot, act, moment(act), k as f32 / 8.0 * TAU, 150);
            assert!((0..150).all(|i| [i, 149 * 150 + i, i * 150, i * 150 + 149].iter().all(|&at| p.px[at] == 0)), "{act:?} {k}");
        } }
    }
}

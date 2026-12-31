use paw_core::brain::{Brain, Button, Frame};
use paw_core::math::{v2, v3, V2, V3};
use paw_core::motion::Act;
use paw_core::pack::Character;
use paw_core::raster::{render, View};
use paw_core::rig::{build, room, DOWN_SIN};
use std::f32::consts::{PI, TAU};

const DT: f32 = 1.0 / 120.0;
const SCALE: f32 = 128.0 / 150.0;
const CANVAS_W: f32 = 230.0;
const CANVAS_H: f32 = 236.0;
const ORIGIN: V2 = v2(115.0, 62.0);

fn who(name: &str) -> Character { Character::parse(match name { "mek" => include_str!("../../characters/mek.toml"), "plathu" => include_str!("../../characters/plathu.toml"), "khaofang" => include_str!("../../characters/khaofang.toml"), _ => include_str!("../../characters/som.toml") }).unwrap() }
fn cat() -> Brain { Brain::new(v2(500.0, 500.0), SCALE, &who("som")) }
/// Runs for `secs` while the pointer moves from `a` to `b` in a straight line.
fn drag(b: &mut Brain, secs: f32, from: V2, to: V2) -> Vec<Frame> {
    let n = (secs / DT).round() as usize;
    (1..=n).map(|i| b.tick(DT, from + (to - from) * (i as f32 / n as f32))).collect()
}
fn stay(b: &mut Brain, secs: f32, at: V2) -> Vec<Frame> { drag(b, secs, at, at) }
fn settled(at: V2) -> (Brain, Frame) { let mut b = cat(); let f = *stay(&mut b, 2.0, at).last().unwrap(); (b, f) }
/// Pointer relative to the middle of the cat's picture, in units.
fn gap(f: &Frame, p: V2) -> V2 { v2(p.x - f.at.x, p.y - (f.at.y - 36.0 * SCALE)) * (1.0 / SCALE) }

#[test]
fn slow_pointer_is_walked_after_and_fast_pointer_is_run_after() {
    for (speed, want) in [(60.0, Act::Walk), (600.0, Act::Run)] {
        let (mut b, f) = settled(v2(600.0, 480.0));
        let from = v2(600.0, 480.0);
        let frames = drag(&mut b, 3.0, from, from + v2(speed * 3.0, 0.0));
        let late = &frames[frames.len() / 2..];
        assert!(late.iter().filter(|f| f.act == want).count() * 10 > late.len() * 9, "{speed} px/s from {:?}: {:?}", f.act, late[late.len() / 2].act);
    }
}

/// The share of the way that it runs, after a pointer that moves steadily in whole pixels.
fn share_run(dir: V2, speed: f32) -> f32 {
    let at = v2(500.0, 500.0);
    let (mut b, _) = settled(at);
    let acts: Vec<Act> = (0..(4.0 / DT) as i32).map(|i| { let p = at + dir * (speed * i as f32 * DT); b.tick(DT, v2(p.x.round(), p.y.round())).act }).collect();
    let run = acts.iter().filter(|a| **a == Act::Run).count();
    let walk = acts.iter().filter(|a| **a == Act::Walk).count();
    assert!(run + walk > acts.len() / 2, "{dir:?} {speed}: it has to keep going");
    run as f32 / (run + walk) as f32
}

#[test]
fn a_leisurely_drag_is_walked_after_in_every_direction() {
    // Pixels a second for a cat of 128 px. Up and down it covers more ground, so it runs a little sooner there.
    for (dir, walk, run) in [(v2(1.0, 0.0), 155.0, 195.0), (v2(-1.0, 0.0), 155.0, 195.0), (v2(0.0, -1.0), 95.0, 130.0), (v2(0.0, 1.0), 95.0, 130.0), (v2(0.7, -0.7), 110.0, 160.0)] {
        assert_eq!(share_run(dir, walk), 0.0, "{dir:?}: runs after {walk} px/s");
        assert!(share_run(dir, run) > 0.8, "{dir:?}: only walks after {run} px/s");
    }
}

#[test]
fn it_catches_up_fast_and_then_stands_still() {
    for to in [v2(1300.0, 480.0), v2(-300.0, 480.0), v2(500.0, 1200.0), v2(520.0, -300.0), v2(1200.0, 1000.0)] {
        let mut b = cat();
        let g = gap(stay(&mut b, 0.9, to).last().unwrap(), to);
        assert!(g.len() < 95.0, "still {:.0} units from {to:?} after 0.9 s", g.len());
        let f = *stay(&mut b, 1.0, to).last().unwrap();
        assert_eq!(f.act, Act::Idle);
        let f2 = stay(&mut b, 0.2, to).last().copied().unwrap();
        assert!((f.at - f2.at).len() < 0.01, "keeps creeping");
    }
}

#[test]
fn it_never_overshoots_or_turns_back() {
    let mut b = cat();
    let to = v2(1300.0, 480.0);
    let frames = stay(&mut b, 2.0, to);
    for w in frames.windows(2) { assert!(w[1].at.x >= w[0].at.x - 0.01, "goes back at {}", w[1].at.x); }
}

#[test]
fn a_trembling_hand_does_not_start_a_walk() {
    let at = v2(620.0, 480.0);
    let (mut b, _) = settled(at);
    for i in 0..240 { let f = b.tick(DT, at + v2((i as f32 * 0.7).sin() * 4.0, (i as f32 * 0.9).cos() * 4.0)); assert!(!matches!(f.act, Act::Walk | Act::Run)); }
}

#[test]
fn it_looks_where_it_goes() {
    // The camera looks down, so a step up the screen covers more ground than a step sideways.
    for (d, want) in [(v2(1.0, 0.0), 0.0f32), (v2(-1.0, 0.0), std::f32::consts::PI), (v2(0.0, 1.0), -std::f32::consts::FRAC_PI_2), (v2(0.0, -1.0), std::f32::consts::FRAC_PI_2)] {
        let mut b = cat();
        let from = v2(500.0, 470.0) + d * 200.0;
        let f = *drag(&mut b, 1.0, from, from + d * 700.0).last().unwrap();
        assert!((f.heading - want).cos() > 0.97, "{d:?}: heading {}", f.heading);
    }
}

#[test]
fn at_rest_it_faces_the_viewer_and_the_pointer() {
    for (to, side) in [(v2(900.0, 480.0), 1.0f32), (v2(100.0, 480.0), -1.0), (v2(900.0, 100.0), 1.0), (v2(100.0, 900.0), -1.0)] {
        let (_, f) = settled(to);
        assert!(f.heading.sin() < -0.3, "shows its back: {}", f.heading);
        assert!(f.heading.cos() * side > 0.3, "looks away from {to:?}: {}", f.heading);
    }
}

#[test]
fn clicks_tap_at_once_even_from_sleep() {
    for wait in [0.5, 6.0, 40.0] { for (button, act, leg) in [(Button::Left, Act::TapLeft, 0), (Button::Right, Act::TapRight, 1)] {
        let at = v2(620.0, 480.0);
        let (mut b, _) = settled(at);
        stay(&mut b, wait, at);
        b.click(button);
        let frames = stay(&mut b, 0.067, at);
        let f = frames.last().unwrap();
        assert_eq!(f.act, act);
        assert!(f.pose.paws[leg].z > 11.0, "after {wait} s the paw is only {} up", f.pose.paws[leg].z);
        assert_eq!(stay(&mut b, 0.7, at).last().unwrap().act, Act::Idle);
    } }
}

#[test]
fn every_click_of_a_quick_series_is_seen() {
    let at = v2(620.0, 480.0);
    let (mut b, _) = settled(at);
    let mut downs = 0;
    for _ in 0..4 {
        b.click(Button::Left);
        let z: Vec<f32> = stay(&mut b, 0.2, at).iter().map(|f| f.pose.paws[0].z).collect();
        if z.windows(3).any(|w| w[1] > w[0] && w[1] >= w[2] && w[1] > 6.0) { downs += 1; }
    }
    assert_eq!(downs, 4);
}

#[test]
fn left_alone_it_sits_stretches_and_sleeps() {
    let at = v2(620.0, 480.0);
    let mut b = cat();
    let mut seen = vec![];
    for f in stay(&mut b, 60.0, at) { if seen.last() != Some(&f.act) { seen.push(f.act); } }
    let tail = &seen[seen.len() - 4..];
    assert_eq!(tail, [Act::Idle, Act::Sit, Act::Stretch, Act::Sleep], "{seen:?}");
    let f = b.tick(DT, at);
    assert!(f.wait.is_infinite(), "asleep it must not ask for another picture, but waits {}", f.wait);
    assert_eq!(b.tick(DT, at).pose, f.pose);
    for _ in 0..50 { let g = b.tick(2.0, at); assert_eq!((g.pose, g.heading, g.at), (f.pose, f.heading, f.at), "asleep, yet the picture changes"); }
    assert_ne!(stay(&mut b, 0.3, at + v2(12.0, 0.0)).last().unwrap().act, Act::Sleep);
}

#[test]
fn quiet_moments_ask_for_few_pictures() {
    let at = v2(620.0, 480.0);
    let (mut b, _) = settled(at);
    assert!(b.tick(DT, at).wait >= 0.03);
    assert!(stay(&mut b, 5.0, at).last().unwrap().wait >= 0.045);
    assert_eq!(b.tick(DT, v2(1200.0, 480.0)).wait, 0.0);
}

/// Where the ball at the end of a front leg shows on the screen.
fn paw_on_screen(c: &Character, f: &Frame, leg: usize) -> V2 {
    let q = paw_core::rig::build(c, &f.pose, f.heading).parts[0].limbs[1 + leg].cones.last().unwrap().b;
    f.at + v2(q.x, -q.y) * SCALE
}
/// Eight directions, near and far.
fn around() -> impl Iterator<Item = V2> { (0..16).map(|i| { let a = i as f32 * TAU / 8.0; v2(500.0, 460.0) + v2(a.cos(), a.sin()) * if i < 8 { 90.0 } else { 600.0 } }) }

#[test]
fn the_paw_comes_down_on_the_pointer() {
    for name in ["som", "plathu", "khaofang", "mek"] { for to in around() { for (button, leg) in [(Button::Left, 0), (Button::Right, 1)] {
        let c = who(name);
        let mut b = Brain::new(v2(500.0, 500.0), SCALE, &c);
        stay(&mut b, 2.0, to);
        b.click(button);
        let frames = stay(&mut b, 0.42, to);
        let hit: Vec<f32> = frames[(0.13 / DT) as usize..(0.22 / DT) as usize].iter().map(|f| (paw_on_screen(&c, f, leg) - to).len()).collect();
        assert!(hit.iter().all(|d| *d < 1.5), "{name} {button:?} at {to:?} misses by {hit:.1?} px");
    } } }
}

#[test]
fn small_moves_are_reached_without_getting_up() {
    let at = v2(620.0, 480.0);
    for d in [v2(8.0, 0.0), v2(-8.0, 0.0), v2(0.0, 5.0), v2(0.0, -5.0)] {
        let (mut b, f) = settled(at);
        b.click(Button::Left);
        let hit = stay(&mut b, 0.17, at + d);
        let g = hit.last().unwrap();
        assert!((g.at - f.at).len() < 0.01, "it walked");
        assert!((paw_on_screen(&who("som"), g, 0) - (at + d)).len() < 1.5, "misses at {d:?}");
    }
}

#[test]
fn a_click_far_away_lands_on_arrival() {
    let (mut b, _) = settled(v2(620.0, 480.0));
    let to = v2(1150.0, 300.0);
    b.click(Button::Left);
    let frames = stay(&mut b, 1.6, to);
    let taps: Vec<&Frame> = frames.iter().filter(|f| f.act == Act::TapLeft).collect();
    assert!(!taps.is_empty(), "the click was lost");
    let nearest = taps.iter().map(|f| (paw_on_screen(&who("som"), f, 0) - to).len()).fold(f32::MAX, f32::min);
    assert!(nearest < 1.5, "misses by {nearest}");
}

#[test]
fn the_pointer_is_never_hidden_behind_a_resting_cat() {
    for name in ["som", "mek"] { for to in around().chain([v2(505.0, 470.0), v2(495.0, 440.0), v2(500.0, 500.0)]) { for secs in [2.0, 8.0] {
        let c = who(name);
        let mut b = Brain::new(v2(500.0, 500.0), SCALE, &c);
        let f = *stay(&mut b, secs, to).last().unwrap();
        let (w, h) = ((CANVAS_W * SCALE).ceil() as usize, (CANVAS_H * SCALE).ceil() as usize);
        let mut px = vec![0; w * h];
        render(&build(&c, &f.pose, f.heading), View { scale: SCALE, origin: ORIGIN }, &mut px, w, h);
        let at = v2(to.x - f.at.x + ORIGIN.x * SCALE, to.y - f.at.y + h as f32 - ORIGIN.y * SCALE);
        let alpha = px[at.y as usize * w + at.x as usize] >> 24;
        assert!(alpha < 128, "{name} {:?} covers {to:?}", f.act);
    } } }
}

#[test]
fn coming_from_below_it_turns_round_to_the_viewer_in_one_smooth_move() {
    for to in [v2(500.0, -200.0), v2(380.0, 0.0), v2(700.0, 100.0), v2(500.0, 1100.0), v2(1300.0, 480.0)] {
        let mut b = cat();
        let frames = stay(&mut b, 2.0, to);
        let turn: Vec<f32> = frames.windows(2).map(|w| (w[1].heading - w[0].heading + PI).rem_euclid(TAU) - PI).collect();
        for (i, w) in turn.windows(2).enumerate() { assert!((w[1] - w[0]).abs() < 0.03, "{to:?}: the turn jerks by {:.3} at {:.2} s", w[1] - w[0], i as f32 * DT); }
        // It faces us almost as soon as it has arrived.
        let there = frames.iter().position(|f| (f.at - frames.last().unwrap().at).len() < 3.0).unwrap();
        let front = frames.iter().rposition(|f| f.heading.sin() > -0.3).map_or(0, |i| i + 1);
        assert!(front as f32 * DT < there as f32 * DT + 0.2, "{to:?}: arrives at {:.2} s but faces us at {:.2} s", there as f32 * DT, front as f32 * DT);
        // Once it has started to turn to us, it does not swing back and forth.
        let last: Vec<f32> = turn[there..].iter().copied().filter(|t| t.abs() > 0.002).collect();
        assert!(last.windows(2).filter(|w| w[0].signum() != w[1].signum()).count() <= 1, "{to:?} swings");
    }
}

#[test]
fn it_steps_round_instead_of_spinning_on_the_spot() {
    for to in [v2(500.0, -200.0), v2(640.0, 380.0), v2(440.0, 520.0), v2(-200.0, 480.0)] {
        let mut b = cat();
        let frames = stay(&mut b, 2.5, to);
        let there = frames.iter().position(|f| (f.at - frames.last().unwrap().at).len() < 8.0).unwrap();
        for w in frames[there..].windows(2) { for leg in 0..4 {
            let spot = |f: &Frame| { let p = f.pose.paws[leg].yaw(f.heading); v3(f.at.x / SCALE + p.x, -f.at.y / SCALE / DOWN_SIN + p.y, 0.0) };
            if w[0].pose.paws[leg].z < 0.01 && w[1].pose.paws[leg].z < 0.01 {
                let slip = (spot(&w[0]) - spot(&w[1])).len();
                assert!(slip < 0.12, "{to:?}: paw {leg} slides {slip:.2} units in one tick");
            }
            assert!((w[0].pose.paws[leg] - w[1].pose.paws[leg]).len() < 4.5, "{to:?}: paw {leg} jumps {:.1}", (w[0].pose.paws[leg] - w[1].pose.paws[leg]).len());
        } }
        let f = frames.last().unwrap();
        for (paw, y) in f.pose.paws.into_iter().zip([6.5, -6.5]) { assert!((paw - v3(13.0, y, 0.0)).len() < 4.5, "{to:?}: stands crooked {paw:?}"); }
    }
}

/// The picture of a cat: how many pixels it has on the screen from (0, 0) to (1920, 1080), how many in all, and how solid it is over `to`.
fn seen(c: &Character, f: &Frame, to: V2) -> (usize, usize, u32) {
    let (w, h) = ((CANVAS_W * SCALE).ceil() as usize, (CANVAS_H * SCALE).ceil() as usize);
    let mut px = vec![0; w * h];
    let mut scene = build(c, &f.pose, f.heading);
    scene.shadows.clear();
    render(&scene, View { scale: SCALE, origin: ORIGIN }, &mut px, w, h);
    let corner = v2(f.at.x - ORIGIN.x * SCALE, f.at.y - h as f32 + ORIGIN.y * SCALE);
    let (mut on, mut all) = (0, 0);
    for y in 0..h { for x in 0..w { if px[y * w + x] >> 24 > 128 {
        let p = corner + v2(x as f32, y as f32);
        all += 1;
        if (0.0..1920.0).contains(&p.x) && (0.0..1080.0).contains(&p.y) { on += 1; }
    } } }
    let at = to - corner;
    let inside = at.x >= 0.0 && at.y >= 0.0 && at.x < w as f32 && at.y < h as f32;
    (on, all, if inside { px[at.y as usize * w + at.x as usize] >> 24 } else { 0 })
}

#[test]
fn at_the_edges_it_stays_on_the_screen_beside_the_pointer_and_still_taps() {
    let c = who("som");
    for to in [v2(900.0, 0.0), v2(900.0, 30.0), v2(900.0, 60.0), v2(2.0, 500.0), v2(1918.0, 500.0), v2(2.0, 2.0), v2(1918.0, 2.0), v2(2.0, 1040.0)] { for from in [v2(700.0, 500.0), v2(1200.0, 700.0)] {
        let mut b = Brain::new(from, SCALE, &c);
        b.screen = Some((v2(0.0, 0.0), v2(1920.0, 1080.0)));
        let f = *stay(&mut b, 2.2, to).last().unwrap();
        let (on, all, cover) = seen(&c, &f, to);
        assert!(on as f32 > all as f32 * 0.93, "{to:?} from {from:?}: only {on} of {all} pixels are on the screen");
        assert!(cover < 128, "{to:?} from {from:?}: covers the pointer");
        b.click(Button::Left);
        assert!(stay(&mut b, 0.1, to).iter().any(|f| f.act == Act::TapLeft), "{to:?} from {from:?}: ignores the click");
        let again = *stay(&mut b, 1.5, to).last().unwrap();
        assert!((again.at - f.at).len() < 1.0, "{to:?}: wanders off");
    } }
}

#[test]
fn nothing_jumps_when_the_move_changes() {
    let mut b = cat();
    let mut all = vec![];
    let a = v2(620.0, 480.0);
    all.extend(stay(&mut b, 1.5, a));
    all.extend(drag(&mut b, 1.0, a, v2(690.0, 480.0)));
    all.extend(drag(&mut b, 1.0, v2(690.0, 480.0), v2(1500.0, 300.0)));
    b.click(Button::Left);
    all.extend(stay(&mut b, 0.1, v2(1500.0, 300.0)));
    b.click(Button::Right);
    all.extend(stay(&mut b, 45.0, v2(1500.0, 300.0)));
    b.click(Button::Left);
    all.extend(drag(&mut b, 1.0, v2(1500.0, 300.0), v2(200.0, 900.0)));
    for w in all.windows(2) {
        let (p, q) = (w[0].pose, w[1].pose);
        assert!((p.head - q.head).len() < 3.2 && (p.chest - q.chest).len() < 2.5, "{:?} to {:?}: head {:.1}", w[0].act, w[1].act, (p.head - q.head).len());
        let turn = (w[0].heading - w[1].heading).sin().abs();
        assert!(turn < 0.35, "{:?} to {:?} turns {turn:.2}", w[0].act, w[1].act);
    }
}

#[test]
fn planted_paws_stay_put_on_the_screen() {
    for (d, speed) in [(v2(1.0, 0.0), 55.0), (v2(-1.0, 0.0), 160.0), (v2(0.0, 1.0), 35.0), (v2(1.0, 0.0), 155.0), (v2(0.0, -1.0), 95.0)] {
        let mut b = cat();
        let from = v2(500.0, 470.0) + d * 70.0;
        let frames = drag(&mut b, 5.0, from, from + d * (speed * 5.0));
        let ground = |f: &Frame, leg: usize| -> V3 { let p = f.pose.paws[leg].yaw(f.heading); v3(f.at.x / SCALE + p.x, -f.at.y / SCALE / 0.479 + p.y, p.z) };
        let (mut slip, mut n) = (0.0f32, 0);
        for w in frames[frames.len() / 2..].windows(2) { for leg in 0..4 {
            if w[0].pose.paws[leg].z < 0.01 && w[1].pose.paws[leg].z < 0.01 { slip += (ground(&w[0], leg) - ground(&w[1], leg)).len(); n += 1; }
        } }
        let step = speed * DT / SCALE;
        assert!(frames[frames.len() / 2..].iter().all(|f| matches!(f.act, Act::Walk | Act::Run)), "{d:?} {speed} px/s: it has to keep going");
        assert!(n > 100 && slip / (n as f32) < step * 0.12, "{d:?} {speed} px/s: slips {:.3} of {step:.3} units a frame", slip / n as f32);
    }
}

#[test]
fn a_long_pause_between_ticks_does_no_harm() {
    let mut b = cat();
    stay(&mut b, 40.0, v2(620.0, 480.0));
    let f = b.tick(3600.0, v2(900.0, 480.0));
    assert!(f.at.x < 700.0 && f.at.x.is_finite());
    let f = *stay(&mut b, 1.0, v2(900.0, 480.0)).last().unwrap();
    assert!(gap(&f, v2(900.0, 480.0)).len() < 80.0);
}

/// The middle between both front paws on the screen, through the skeleton's own eyes.
fn arms_on_screen(c: &Character, f: &Frame) -> V2 { (paw_on_screen(c, f, 0) + paw_on_screen(c, f, 1)) * 0.5 }

#[test]
fn a_middle_click_brings_down_both_paws() {
    let to = v2(620.0, 480.0);
    let (mut b, _) = settled(to);
    b.click(Button::Middle);
    let f = *stay(&mut b, 0.18, to).last().unwrap();
    assert_eq!(f.act, Act::TapBoth);
    assert!((arms_on_screen(&who("som"), &f) - to).len() < 3.0, "misses by {:.1}", (arms_on_screen(&who("som"), &f) - to).len());
}

#[test]
fn it_clings_to_the_pointer_while_something_is_dragged() {
    for (name, dir) in [("som", v2(1.0, 0.2)), ("mek", v2(-1.0, 0.0)), ("som", v2(0.0, -1.0))] {
        let c = who(name);
        let from = v2(620.0, 480.0);
        let mut b = Brain::new(v2(500.0, 500.0), SCALE, &c);
        stay(&mut b, 2.0, from);
        b.click(Button::Left);
        b.press(true);
        let frames = drag(&mut b, 1.0, from, from + dir * 500.0);
        for (i, f) in frames.iter().enumerate().skip((0.35 / DT) as usize) {
            let p = from + dir * (500.0 * (i + 1) as f32 / frames.len() as f32);
            assert_eq!(f.act, Act::Hold, "{name} {dir:?} at {:.2} s", i as f32 * DT);
            assert!((arms_on_screen(&c, f) - p).len() < 1.0, "{name}: lets go by {:.1} px", (arms_on_screen(&c, f) - p).len());
        }
        // It swings behind, and not over the top.
        let lean = frames.iter().map(|f| f.pose.tip.abs().max(f.pose.lean.abs())).fold(0.0, f32::max);
        assert!(lean < 1.0 && (dir.x == 0.0 || lean > 0.08), "{dir:?}: {lean}");
        b.press(false);
        let to = from + dir * 500.0;
        let after = stay(&mut b, 1.2, to);
        assert!(after[..5].iter().all(|f| f.act != Act::Hold));
        assert_eq!(after.last().unwrap().act, Act::Idle);
        assert!(gap(after.last().unwrap(), to).len() < 60.0);
    }
}

#[test]
fn holding_the_button_without_moving_is_only_a_tap() {
    let to = v2(620.0, 480.0);
    let (mut b, _) = settled(to);
    b.click(Button::Left);
    b.press(true);
    assert!(stay(&mut b, 1.5, to).iter().all(|f| f.act != Act::Hold));
}

#[test]
fn it_runs_up_to_a_drag_that_starts_far_away_before_it_clings() {
    let (mut b, _) = settled(v2(200.0, 480.0));
    let from = v2(1400.0, 480.0);
    b.press(true);
    let frames = drag(&mut b, 1.5, from, from + v2(150.0, 0.0));
    let first = frames.iter().position(|f| f.act == Act::Hold).expect("never clings");
    assert!(frames[..first].iter().any(|f| f.act == Act::Run));
    for w in frames.windows(2) { assert!((w[1].at - w[0].at).len() < 130.0, "leaps {:.0} px", (w[1].at - w[0].at).len()); }
}

#[test]
fn the_wheel_makes_it_roll_over_for_as_long_as_it_turns() {
    let to = v2(620.0, 480.0);
    for forward in [true, false] {
        let (mut b, f0) = settled(to);
        b.scroll(forward);
        let frames = stay(&mut b, 1.0, to);
        assert!(frames[..5].iter().any(|f| f.act == Act::Roll), "does not start at once");
        let rolled = frames.iter().filter(|f| f.act == Act::Roll).count() as f32 * DT;
        assert!((0.5..0.75).contains(&rolled), "one notch: {rolled} s");
        let tip = frames[(0.3 / DT) as usize].pose.tip;
        assert!(if forward { tip > 1.0 } else { tip < -1.0 }, "{forward}: {tip}");
        let f = frames.last().unwrap();
        assert!(f.pose.tip.abs() < 0.01 && (f.at - f0.at).len() < 1.0);
        // Never unwinds the whole turn it has just made.
        for w in frames.windows(2) { let d = (w[1].pose.tip - w[0].pose.tip + PI).rem_euclid(TAU) - PI; assert!(d.abs() < 0.5, "{d}"); }
        let mut long = 0;
        for i in 0..(2.0 / DT) as i32 {
            if i % 8 == 0 { b.scroll(forward); }
            if b.tick(DT, to).act == Act::Roll { long += 1; }
        }
        assert!(long as f32 * DT > 1.7, "stops while the wheel still turns: {:.2} s", long as f32 * DT);
    }
}

/// Whatever moment of the roll the last picture shows, what is down stays down: no leg kicks up again when it stops.
#[test]
fn no_leg_hops_when_a_roll_is_over() {
    let to = v2(620.0, 480.0);
    let mut worst = vec![];
    for name in ["som", "mek", "plathu", "khaofang"] { for rate in [60.0f32, 75.0, 144.0] { for forward in [true, false] { for part in 0..6 { for notches in [1, 4] {
        let mut b = Brain::new(v2(500.0, 500.0), SCALE, &who(name));
        stay(&mut b, 2.0, to);
        b.tick(part as f32 / 6.0 / rate, to);
        for _ in 0..notches { b.scroll(forward); for _ in 0..6 { b.tick(1.0 / rate, to); } }
        let frames: Vec<Frame> = (0..(3.0 * rate) as i32).map(|_| b.tick(1.0 / rate, to)).collect();
        let end = frames.iter().rposition(|f| f.act == Act::Roll).unwrap();
        for leg in 0..4 {
            let (mut low, mut up) = (f32::MAX, 0.0f32);
            for f in &frames[end..(end + rate as usize).min(frames.len())] { let z = f.pose.paws[leg].z + f.pose.lift; low = low.min(z); up = up.max(z - low); }
            if up > 0.3 { worst.push(format!("{name} {rate} Hz forward {forward} part {part} x{notches} leg {leg}: {up:.1}")); }
        }
    } } } } }
    assert!(worst.is_empty(), "{} {:#?}", worst.len(), &worst[..worst.len().min(12)]);
}

/// The pointer goes to and fro `times` a second, `wide` pixels each way, for `secs`; then it rests.
fn shake(b: &mut Brain, at: V2, times: f32, wide: f32, secs: f32) -> Vec<Frame> {
    let mut all: Vec<Frame> = (0..(secs / DT) as i32).map(|i| b.tick(DT, at + v2((i as f32 * DT * times * TAU).sin() * wide, 0.0))).collect();
    all.extend(stay(b, 5.0, at));
    all
}

#[test]
fn a_gentle_shake_is_a_stroke_and_a_hard_one_makes_it_dizzy() {
    let at = v2(620.0, 480.0);
    let acts = |f: &[Frame]| (f.iter().any(|f| f.act == Act::Purr), f.iter().any(|f| f.act == Act::Dizzy));
    let (mut b, _) = settled(at);
    let f = shake(&mut b, at, 3.0, 60.0, 1.6);
    assert_eq!(acts(&f), (true, false), "gentle");
    assert_eq!(f[f.len() - 200].act, Act::Idle, "goes on for too long");
    let (mut b, _) = settled(at);
    let f = shake(&mut b, at, 5.0, 260.0, 1.2);
    assert!(acts(&f).1, "hard");
    assert_ne!(f.last().unwrap().act, Act::Dizzy);
    assert!(f.last().unwrap().pose.lean.abs() < 0.01);
}

/// A clock that only ever grows gets too coarse to tell two moments apart.
#[test]
fn after_weeks_of_use_a_slow_sway_is_still_no_shake() {
    let mut b = cat();
    // 200 hours in the longest steps it takes.
    for _ in 0..200 * 3600 * 10 { b.tick(0.1, v2(500.0, 500.0)); }
    let f: Vec<Frame> = (0..240 * 24).map(|i| b.tick(1.0 / 240.0, v2(500.0 + (i as f32 / 240.0 * PI / 2.0).sin() * 80.0, 500.0))).collect();
    assert!(f.iter().all(|f| f.act != Act::Dizzy));
}

#[test]
fn ordinary_mouse_work_is_not_a_shake() {
    let at = v2(620.0, 480.0);
    let quiet = |f: &[Frame]| f.iter().all(|f| !matches!(f.act, Act::Purr | Act::Dizzy));
    let (mut b, _) = settled(at);
    // There and back once, and once more a second later.
    for _ in 0..2 { for (p, q) in [(at, at + v2(500.0, 0.0)), (at + v2(500.0, 0.0), at)] { assert!(quiet(&drag(&mut b, 0.2, p, q))); } assert!(quiet(&stay(&mut b, 1.0, at))); }
    // Round and round.
    for times in [1.5, 3.0] {
        let f: Vec<Frame> = (0..600).map(|i| { let a = i as f32 * DT * times * TAU; b.tick(DT, at + v2(a.cos(), a.sin()) * 150.0) }).collect();
        assert!(quiet(&f), "{times} circles a second");
    }
    // A trembling hand.
    let f: Vec<Frame> = (0..600).map(|i| b.tick(DT, at + v2((i as f32 * 0.7).sin() * 6.0, 0.0))).collect();
    assert!(quiet(&f), "trembling");
}

#[test]
fn falling_over_it_shows_its_face_on_both_sides() {
    for to in [v2(620.0, 480.0), v2(380.0, 480.0)] {
        let (mut b, _) = settled(to);
        let f = shake(&mut b, to, 5.0, 260.0, 1.2);
        let down = f.iter().filter(|f| f.act == Act::Dizzy).max_by(|a, b| a.pose.lean.abs().total_cmp(&b.pose.lean.abs())).expect("not dizzy");
        // The top of the head points away from the viewer and up the screen, so the belly and the face are in front.
        let top = paw_core::rig::spot(&down.pose, down.heading, v3(0.0, 0.0, 60.0)) - paw_core::rig::spot(&down.pose, down.heading, v3(0.0, 0.0, 0.0));
        assert!(top.y > 10.0, "{to:?}: {top:?}");
    }
}

#[test]
fn a_new_size_keeps_it_where_it_stands() {
    let to = v2(620.0, 480.0);
    let (mut b, f) = settled(to);
    b.set_scale(SCALE * 1.25);
    let g = b.tick(DT, to);
    assert!((g.at - f.at).len() < 3.0);
    for i in 0..4 { assert!((g.pose.paws[i] - f.pose.paws[i]).len() < 1.0, "paw {i} jumps"); }
    b.set_scale(SCALE * 3.0); // now far too close to the pointer
    let g = *stay(&mut b, 1.5, to).last().unwrap();
    assert!(to.x - g.at.x > 27.0 * SCALE * 3.0 - 13.0 * SCALE * 3.0 && g.pose.paws.iter().all(|p| p.z < 0.01), "{:?}", g.at);
}

#[test]
fn nothing_it_does_is_cut_off() {
    for name in ["som", "mek"] {
        let c = who(name);
        let r = room(&c);
        let (w, h) = (r.w.ceil() as usize, r.h.ceil() as usize);
        let mut b = Brain::new(v2(500.0, 500.0), 1.0, &c);
        let at = v2(600.0, 500.0);
        let mut all = stay(&mut b, 1.0, at);
        b.press(true);
        for i in 0..5 { let far = v2(if i % 2 == 0 { 900.0 } else { -900.0 }, 0.0); all.extend(drag(&mut b, 0.35, at - far * 0.5, at + far * 0.5)); }
        b.press(false);
        all.extend(stay(&mut b, 1.0, at));
        b.scroll(true);
        all.extend(stay(&mut b, 0.8, at));
        all.extend(shake(&mut b, at, 5.0, 260.0, 1.0));
        for a in [Act::Hold, Act::Roll, Act::Dizzy] { assert!(all.iter().any(|f| f.act == a), "{a:?} is missing"); }
        for f in all.iter().step_by(4) {
            let mut px = vec![0; w * h];
            render(&build(&c, &f.pose, f.heading), View { scale: 1.0, origin: r.origin }, &mut px, w, h);
            let edge = (0..w).any(|x| px[x] != 0 || px[(h - 1) * w + x] != 0) || (0..h).any(|y| px[y * w] != 0 || px[y * w + w - 1] != 0);
            assert!(!edge, "{name}: {:?} tip {:.2} lean {:.2}", f.act, f.pose.tip, f.pose.lean);
        }
    }
}

#[test]
fn an_eager_cat_is_there_sooner_and_a_calm_one_later() {
    let to = v2(1300.0, 480.0);
    let time = |eager: f32| { let mut b = cat(); b.eager = eager; stay(&mut b, 4.0, to).iter().position(|f| (f.at - to).len() < 60.0).unwrap() as f32 * DT };
    let (calm, normal, eager) = (time(0.55), time(1.0), time(1.8));
    assert!(calm > normal * 1.3 && eager < normal * 0.8, "{calm} {normal} {eager}");
}

#[test]
fn whatever_its_arms_are_like_the_paws_it_draws_hold_the_pointer() {
    for name in ["som", "plathu", "khaofang", "mek"] {
        let c = who(name);
        let from = v2(620.0, 480.0);
        let mut b = Brain::new(v2(500.0, 500.0), SCALE, &c);
        stay(&mut b, 2.0, from);
        b.click(Button::Left);
        b.press(true);
        let frames = drag(&mut b, 1.0, from, from + v2(400.0, 100.0));
        for (i, f) in frames.iter().enumerate().skip((0.45 / DT) as usize) {
            let p = from + v2(400.0, 100.0) * ((i + 1) as f32 / frames.len() as f32);
            let scene = paw_core::rig::build(&c, &f.pose, f.heading);
            let ends = [1, 2].map(|i| scene.parts[0].limbs[i].cones.last().unwrap().b);
            let at = f.at + v2(ends[0].x + ends[1].x, -(ends[0].y + ends[1].y)) * (0.5 * SCALE);
            assert!((at - p).len() < 1.0, "{name}: lets go by {:.1} px", (at - p).len());
        }
        // Let go, its feet go on from where they are.
        b.press(false);
        let to = from + v2(400.0, 100.0);
        let after: Vec<Frame> = std::iter::once(*frames.last().unwrap()).chain(stay(&mut b, 0.6, to)).collect();
        let paw = |f: &Frame, i: usize| { let q = paw_core::rig::build(&c, &f.pose, f.heading).parts[0].limbs[i].cones.last().unwrap().b; f.at + v2(q.x, -q.y) * SCALE };
        for w in after.windows(2) { for i in [1, 2] { let d = (paw(&w[1], i) - paw(&w[0], i)).len() / SCALE; assert!(d < 9.0, "{name}: a paw jumps {d:.1}"); } }
    }
}

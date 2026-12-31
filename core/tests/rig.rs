use paw_core::math::{v2, V2};
use paw_core::motion::{pose, Act};
use paw_core::pack::{Character, EarShape, EyeShape, Pattern, TailShape};
use paw_core::raster::{render, Shape, View};
use paw_core::rig::{build, room};
use std::f32::consts::TAU;

/// Enough for the ordinary cats these tests look at.
const CANVAS_W: f32 = 230.0;
const CANVAS_H: f32 = 236.0;
const ORIGIN: V2 = v2(115.0, 62.0);

fn som() -> Character { Character::parse(include_str!("../../characters/som.toml")).unwrap() }
fn draw(c: &Character, act: Act, t: f32, heading: f32) -> (Vec<u32>, usize, usize) {
    let (w, h) = (CANVAS_W as usize, CANVAS_H as usize);
    let mut px = vec![0; w * h];
    render(&build(c, &pose(act, t, c.motion.bounce), heading), View { scale: 1.0, origin: v2(ORIGIN.x, ORIGIN.y) }, &mut px, w, h);
    (px, w, h)
}
fn touches_edge(px: &[u32], w: usize, h: usize) -> bool {
    (0..w).any(|x| px[x] != 0 || px[(h - 1) * w + x] != 0) || (0..h).any(|y| px[y * w] != 0 || px[y * w + w - 1] != 0)
}
fn count(px: &[u32], rgb: u32) -> usize { px.iter().filter(|&&p| p & 0xFF_FFFF == rgb).count() }

/// One test per ear shape, so they run side by side.
#[test]
fn nothing_is_cut_off_with_pointed_ears() { biggest_fits(EarShape::Pointed); }
#[test]
fn nothing_is_cut_off_with_round_ears() { biggest_fits(EarShape::Round); }
#[test]
fn nothing_is_cut_off_with_floppy_ears() { biggest_fits(EarShape::Floppy); }
#[test]
fn nothing_is_cut_off_with_long_ears() { biggest_fits(EarShape::Long); }
#[test]
fn nothing_is_cut_off_with_curved_ears() { biggest_fits(EarShape::Curved); }

fn biggest_fits(ears: EarShape) {
    let mut big = som();
    let r = paw_core::pack::limits();
    big.head.size = r.scale.1; big.body.length = r.long.1; big.body.girth = r.scale.1; big.body.legs = r.scale.1;
    big.ears.size = r.ear.1; big.tail.length = r.scale.1; big.motion.bounce = r.bounce.1;
    big.ears.shape = ears;
    std::thread::scope(|s| for tail in [TailShape::Thin, TailShape::Fluffy, TailShape::Curl, TailShape::Stub, TailShape::Plume, TailShape::Rudder, TailShape::Brush, TailShape::Bushy] {
        let mut big = big.clone();
        s.spawn(move || {
        big.tail.shape = tail;
        let r = room(&big);
        for act in Act::ALL { for k in 0..8 { for t in [0.0, 0.3, 0.6] {
            let (w, h) = (r.w.ceil() as usize, r.h.ceil() as usize);
            let mut px = vec![0; w * h];
            render(&build(&big, &pose(act, act.length() * t, big.motion.bounce), k as f32 / 8.0 * TAU), View { scale: 1.0, origin: r.origin }, &mut px, w, h);
            assert!(!touches_edge(&px, w, h), "{ears:?} {tail:?} {act:?} heading {k} t {t}");
        } } }
        });
    });
}

#[test]
fn eyes_show_from_the_front_and_not_from_behind() {
    let c = som();
    let iris = (c.eyes.color.r as u32) << 16 | (c.eyes.color.g as u32) << 8 | c.eyes.color.b as u32;
    let (front, ..) = draw(&c, Act::Idle, 0.0, -TAU / 4.0);
    let (back, ..) = draw(&c, Act::Idle, 0.0, TAU / 4.0);
    assert!(count(&front, iris) > 12, "{}", count(&front, iris));
    assert_eq!(count(&back, iris), 0);
}

#[test]
fn collar_shows_from_the_front() {
    let c = som();
    let band = c.extras.collar.unwrap();
    let bare = { let mut c = c.clone(); c.extras.collar = None; draw(&c, Act::Idle, 0.0, -0.8).0 };
    let blue = |px: &[u32]| px.iter().filter(|&&p| (p & 255) as i32 - (p >> 16 & 255) as i32 > 30).count();
    assert!(band.b > band.r && blue(&bare) == 0);
    for h in [-0.8, -TAU / 4.0, -2.4] { let n = blue(&draw(&c, Act::Idle, 0.0, h).0); assert!(n > 15, "heading {h}: {n}"); }
}

#[test]
fn walking_sideways_still_shows_the_face() {
    let c = som();
    let iris = (c.eyes.color.r as u32) << 16 | (c.eyes.color.g as u32) << 8 | c.eyes.color.b as u32;
    for h in [0.0, TAU / 2.0] {
        let (w, size) = (690, 660);
        let mut px = vec![0; w * size];
        render(&build(&c, &pose(Act::Walk, 0.1, 1.0), h), View { scale: 3.0, origin: ORIGIN }, &mut px, w, size);
        assert!(count(&px, iris) > 90, "heading {h}: {}", count(&px, iris));
    }
}

#[test]
fn front_view_is_nearly_symmetric() {
    let mut c = som();
    c.coat.pattern = Pattern::Solid;
    c.tail.shape = TailShape::Stub;
    // Compare the opaque outline only: the light comes from one side on purpose.
    let (px, w, h) = draw(&c, Act::Idle, 0.0, -TAU / 4.0);
    let mid = ORIGIN.x as usize;
    let (mut diff, mut all) = (0, 0);
    for y in 0..h { for d in 0..mid.min(w - mid) {
        let (l, r) = (px[y * w + mid - 1 - d] >> 24 > 128, px[y * w + mid + d] >> 24 > 128);
        diff += (l != r) as usize; all += (l || r) as usize;
    } }
    assert!(diff * 20 < all, "{diff} of {all}");
}

#[test]
fn every_pattern_looks_different() {
    let mut seen = vec![];
    for p in [Pattern::Solid, Pattern::Tabby, Pattern::Patches, Pattern::Points, Pattern::Tuxedo, Pattern::Ragdoll, Pattern::Fox, Pattern::Panda, Pattern::RedPanda, Pattern::Otter] {
        let mut c = som();
        c.coat.pattern = p;
        let px = draw(&c, Act::Idle, 0.0, -0.8).0;
        assert!(!seen.contains(&px), "{p:?}");
        seen.push(px);
    }
}

#[test]
fn every_tail_lies_down_when_asleep() {
    let mut c = som();
    // How high the drawing reaches in the columns behind the head, seen from the front right.
    let mut top = |tail: TailShape| {
        c.tail.shape = tail;
        let (px, w, h) = draw(&c, Act::Sleep, 0.5, -2.3);
        (0..h).find(|y| (ORIGIN.x as usize + 14..w).any(|x| px[y * w + x] >> 24 > 128)).map(|y| h - y).unwrap()
    };
    let body = top(TailShape::Stub);
    for tail in [TailShape::Thin, TailShape::Fluffy, TailShape::Curl, TailShape::Plume, TailShape::Rudder] {
        let t = top(tail);
        assert!(t <= body + 8, "{tail:?} sticks up {} over the body", t - body);
    }
}

fn big(c: &Character, p: &paw_core::motion::Pose, heading: f32) -> (Vec<u32>, usize, usize) {
    let (w, h) = (CANVAS_W as usize * 2, CANVAS_H as usize * 2);
    let mut px = vec![0; w * h];
    render(&build(c, p, heading), View { scale: 2.0, origin: ORIGIN }, &mut px, w, h);
    (px, w, h)
}

#[test]
fn paws_never_cover_the_face() {
    let c = som();
    let iris = (c.eyes.color.r as u32) << 16 | (c.eyes.color.g as u32) << 8 | c.eyes.color.b as u32;
    std::thread::scope(|s| for act in Act::ALL { let c = &c; s.spawn(move || for k in 0..16 { for i in 0..8 {
        let p = pose(act, act.length() * i as f32 / 8.0, 1.0);
        let mut tucked = p;
        for leg in 0..2 { tucked.paws[leg] = paw_core::math::v3(p.chest.x - 6.0, p.paws[leg].y, 0.0); }
        let h = k as f32 / 16.0 * TAU;
        let (with, without) = (count(&big(c, &p, h).0, iris), count(&big(c, &tucked, h).0, iris));
        assert!(with + 2 >= without, "{act:?} frame {i} heading {k}/16: a paw hides the eyes ({with} of {without})");
    } }); });
}

#[test]
fn legs_join_the_body_without_a_line() {
    // One flat colour of fur: inside the drawing, neighbours may only differ as much as soft light does.
    let mut c = som();
    c.coat.pattern = Pattern::Solid;
    c.coat.belly = c.coat.base;
    c.extras.collar = None;
    for act in [Act::Walk, Act::Run, Act::Idle] { for h in [0.0, -0.5, -2.7, TAU / 2.0] { for i in 0..6 {
        let mut p = pose(act, act.length() * i as f32 / 6.0, 1.0);
        p.head.z += 30.0; // the face would hang in front of the chest
        let (px, w, hh) = big(&c, &p, h);
        // Between the hip and the chest, from the spine down to where the legs come apart.
        let at = |q: paw_core::math::V3| { let q = q.yaw(h); (ORIGIN.x + q.x, ORIGIN.y + q.z * 0.878 + q.y * 0.479) };
        let ((x0, y0), (x1, y1)) = (at(p.hip), at(p.chest));
        for s in 0..=20 { for down in 0..10 {
            let t = s as f32 / 20.0;
            let (x, y) = (x0 + (x1 - x0) * t, y0 + (y1 - y0) * t - down as f32);
            let (x, y) = ((x * 2.0) as usize, hh - (y * 2.0) as usize);
            let green = |x: usize, y: usize| (px[y * w + x] >> 8 & 255) as i32;
            let solid = (0..3).all(|d| px[(y + d) * w + x] >> 24 == 255 && px[y * w + x + d] >> 24 == 255);
            if !solid { continue; }
            let step = (green(x, y) - green(x + 1, y)).abs().max((green(x, y) - green(x, y + 1)).abs());
            assert!(step <= 16, "{act:?} frame {i} heading {h}: a jump of {step} at {t:.2}, {down} below the spine");
        } }
    } } }
}

#[test]
fn eyes_are_big_for_the_face() {
    let c = som();
    let mut p = pose(Act::Idle, 0.0, 1.0);
    p.head_roll = 0.0;
    let (px, w, h) = big(&c, &p, -TAU / 4.0);
    let iris = (c.eyes.color.r as u32) << 16 | (c.eyes.color.g as u32) << 8 | c.eyes.color.b as u32;
    let rows: Vec<usize> = (0..h).filter(|y| (0..w).any(|x| px[y * w + x] & 0xFF_FFFF == iris)).collect();
    let mid = rows[rows.len() / 2];
    let face = (0..w).filter(|x| px[mid * w + x] >> 24 > 128).count();
    assert!(rows.len() * 100 >= face * 24, "eyes {} high on a face {face} wide", rows.len());
}

#[test]
fn nothing_of_the_face_shows_from_behind() {
    let mut c = som();
    c.coat.inner_ear = paw_core::pack::Color::hex(0x00FF00);
    c.extras.collar = None;
    for act in [Act::Idle, Act::Walk, Act::Run, Act::Sit] { for i in 0..4 { for h in [TAU / 4.0, TAU / 4.0 - 0.5, TAU / 4.0 + 0.5] {
        let px = big(&c, &pose(act, act.length() * i as f32 / 4.0, 1.0), h).0;
        let ear = px.iter().filter(|&&p| (p >> 8 & 255) > (p >> 16 & 255) + 20 && p >> 24 == 255).count();
        assert!(ear < 6, "{act:?} frame {i} heading {h}: {ear} pixels of inner ear");
        assert!(count(&px, 0xFF_FFFF) < 3, "{act:?} frame {i} heading {h}: a glint without an eye");
    } } }
}

#[test]
fn from_behind_the_collar_is_not_painted_over_the_head() {
    let px = big(&som(), &pose(Act::TapLeft, 0.1, 1.0), TAU / 4.0).0;
    let n = px.iter().filter(|&&p| (p & 255) as i32 - (p >> 16 & 255) as i32 > 30).count();
    assert!(n < 150, "{n} pixels of collar across the back of the head"); // it was 661
}

#[test]
fn a_raised_tail_stays_out_of_the_head() {
    let mut c = som();
    for tail in [TailShape::Thin, TailShape::Fluffy, TailShape::Curl, TailShape::Plume, TailShape::Rudder] { for act in Act::ALL { for i in 0..8 {
        c.tail.shape = tail;
        let scene = build(&c, &pose(act, act.length() * i as f32 / 8.0, 1.0), 0.0);
        let skull = scene.parts.last().unwrap().limbs[0].cones[0];
        let axis = skull.b - skull.a;
        for ball in &scene.parts[0].limbs.last().unwrap().cones {
            let t = ((ball.b - skull.a).dot(axis) / axis.dot(axis)).clamp(0.0, 1.0);
            let gap = (ball.b - (skull.a + axis * t)).len() - skull.ra - ball.rb;
            assert!(gap > -1.5, "{tail:?} {act:?} frame {i}: the tail is {} deep in the head", -gap);
        }
    } } }
}

#[test]
fn all_black_cat_shows_only_its_eyes() {
    let c = Character::parse(include_str!("../../characters/muek.toml")).unwrap();
    for act in Act::ALL { for h in [0.0, -0.8, -TAU / 4.0, -2.4] { for t in [0.2, 0.5] {
        let px = big(&c, &pose(act, act.length() * t, 1.0), h).0;
        // Leave out the rim: only pixels whose whole surroundings are solid count.
        let (w, eye) = (CANVAS_W as usize * 2, c.eyes.color);
        let odd = (0..px.len()).filter(|&i| i > 6 * w && i + 6 * w < px.len() && {
            let (r, g, b) = ((px[i] >> 16 & 255) as i32, (px[i] >> 8 & 255) as i32, (px[i] & 255) as i32);
            // Bright, and neither the hue of the eye nor a white glint.
            let eyeish = r * 10 > eye.r as i32 * 2 && (r * eye.g as i32 - g * eye.r as i32).abs() < 45 * 255;
            let near = |d: usize| [i - d, i + d, i - d * w, i + d * w].iter().all(|&j| px[j] >> 24 == 255 && px[j] & 0xFF_FFFF != 0xFF_FDF8);
            (1..=5).all(near) && r.max(g).max(b) > 70 && !eyeish && !(r > 200 && g > 200 && b > 200)
        }).count();
        assert!(odd < 12, "{act:?} heading {h}: {odd} bright pixels that are not eyes");
    } } }
    assert!(c.extras.collar.is_none() && c.warnings().is_empty());
}

/// How far apart two cones are, by trying points along both. Negative means one is inside the other.
fn gap(a: &paw_core::raster::Cone, b: &paw_core::raster::Cone) -> f32 {
    let mut best = f32::MAX;
    for i in 0..=8 { for j in 0..=8 {
        let (s, t) = (i as f32 / 8.0, j as f32 / 8.0);
        let (p, q) = (a.a + (a.b - a.a) * s, b.a + (b.b - b.a) * t);
        best = best.min((p - q).len() - (a.ra + (a.rb - a.ra) * s) - (b.ra + (b.rb - b.ra) * t));
    } }
    best
}

#[test]
fn front_and_hind_legs_never_run_into_each_other() {
    for file in [include_str!("../../characters/som.toml"), include_str!("../../characters/mek.toml")] {
        let c = Character::parse(file).unwrap();
        for act in [Act::Walk, Act::Run] { let mut worst = (0.0, 0); for i in 0..32 {
            let scene = build(&c, &pose(act, act.length() * i as f32 / 32.0, 1.0), 0.0);
            let legs = &scene.parts[0].limbs[1..5];
            for front in &legs[..2] { for hind in &legs[2..] {
                // Below the knee; above it they are both inside the body.
                let near = |l: &paw_core::raster::Limb| l.cones[l.cones.len().saturating_sub(4)..].to_vec();
                for a in near(front) { for b in near(hind) { if gap(&a, &b) < worst.0 { worst = (gap(&a, &b), i); } } }
            } }
        }
        assert!(worst.0 > -0.8, "{} {act:?} frame {}/32: legs {:.1} deep in each other", c.id, worst.1, -worst.0);
        }
    }
}

#[test]
fn eyes_sit_close_together() {
    let c = som();
    let mut p = pose(Act::Idle, 0.0, 1.0);
    p.head_roll = 0.0;
    let (px, w, _) = big(&c, &p, -TAU / 4.0);
    let iris = (c.eyes.color.r as u32) << 16 | (c.eyes.color.g as u32) << 8 | c.eyes.color.b as u32;
    let mid = |left: bool| {
        let xs: Vec<usize> = (0..px.len()).filter(|&i| px[i] & 0xFF_FFFF == iris && ((i % w) < ORIGIN.x as usize * 2) == left).map(|i| i % w).collect();
        (*xs.iter().min().unwrap() + *xs.iter().max().unwrap()) as f32 / 2.0
    };
    let apart = mid(false) - mid(true);
    // They were 75.0 apart at first; 10 to 12 percent closer looks better.
    assert!((0.88..=0.90).contains(&(apart / 75.0)), "{apart} apart");
}

fn mek() -> Character { Character::parse(include_str!("../../characters/mek.toml")).unwrap() }
fn luma(p: u32) -> f32 { (0.299 * (p >> 16 & 255) as f32 + 0.587 * (p >> 8 & 255) as f32 + 0.114 * (p & 255) as f32) / 255.0 }

/// Mek seen from the front with a level head, twice as large, and for the right and the left eye: middle, half width, half height.
fn mek_in_front() -> (Vec<u32>, usize, [[i32; 4]; 2]) {
    let mut p = pose(Act::Idle, 0.0, 1.0);
    (p.head_roll, p.head_yaw, p.head_pitch) = (0.0, 0.0, 0.0);
    let (px, w, _) = big(&mek(), &p, -TAU / 4.0);
    let mid = ORIGIN.x as i32 * 2;
    let blue: Vec<(i32, i32)> = (0..px.len()).filter(|&i| (px[i] & 255) as i32 - (px[i] >> 16 & 255) as i32 > 60).map(|i| ((i % w) as i32, (i / w) as i32)).collect();
    let eyes = [-1, 1].map(|s| {
        let one: Vec<_> = blue.iter().filter(|e| (e.0 - mid) * s > 0).collect();
        let (l, r) = (one.iter().map(|e| e.0).min().unwrap(), one.iter().map(|e| e.0).max().unwrap());
        let (t, b) = (one.iter().map(|e| e.1).min().unwrap(), one.iter().map(|e| e.1).max().unwrap());
        [(l + r) / 2, (t + b) / 2, (r - l) / 2 + 1, (b - t) / 2 + 1]
    });
    (px, w, eyes)
}

/// Not a panda: the eye sits in the lower inner corner of its patch, which goes up over it and out to the cheek.
#[test]
fn the_mask_of_a_ragdoll_lies_above_and_outside_its_eyes() {
    assert!(mek().coat.pattern == Pattern::Ragdoll && mek().warnings().is_empty(), "{:?}", mek().warnings());
    let (px, w, eyes) = mek_in_front();
    let at = |x: i32, y: i32| luma(px[y as usize * w + x as usize]);
    let mid = ORIGIN.x as i32 * 2;
    let y = eyes[0][1];
    // White from the crown down between the eyes to the nose.
    for y in y - 36..y + 8 { assert!(at(mid, y) > 0.85, "row {y}: {:.2} between the eyes", at(mid, y)); }
    for (s, &[x, y, a, b]) in [-1, 1].into_iter().zip(&eyes) {
        for (dark, what, dx, dy) in [(true, "above", 0.0, -2.0), (true, "outside", 2.0, 0.0), (true, "above and outside", 1.8, -1.8), (true, "towards the cheek", 2.6, 0.7),
            (false, "at the inner corner", -1.7, 0.4), (false, "below", -0.3, 1.8), (false, "below the inner corner", -1.2, 1.4)] {
            let l = at(x + (s as f32 * dx * a as f32) as i32, y + (dy * b as f32) as i32);
            assert!(if dark { l < 0.62 } else { l > 0.8 }, "side {s}, {what} the eye: {l:.2}");
        }
        // Straight up beside the eye: dark, a gap of white, and only then the ear.
        let up: Vec<f32> = (0..y).rev().map(|y| px[y as usize * w + (x + 10 * s) as usize]).take_while(|q| q >> 24 == 255).map(luma).collect();
        let patch = up.iter().skip(b as usize).position(|&l| l > 0.85).expect("no white above the patch") + b as usize;
        let gap = up[patch..].iter().position(|&l| l < 0.7).unwrap_or(up.len() - patch);
        assert!(patch >= 16 && gap >= 6, "side {s}: {patch} pixels of patch above the eye, then {gap} of white");
    }
}

/// In front dark only along the rim above, at the back dark all over, with sides that bulge and a round tip.
#[test]
fn the_ears_of_a_ragdoll_are_dark_at_the_rim_only() {
    let c = mek();
    for (behind, h) in [(false, -TAU / 4.0), (true, TAU / 4.0)] {
        let mut c = c.clone();
        c.tail.shape = TailShape::Stub;
        let mut p = pose(Act::Idle, 0.0, 1.0);
        (p.head_roll, p.head_yaw, p.head_pitch) = (0.0, 0.0, 0.0);
        let mut scene = build(&c, &p, h);
        scene.outline = 0.0;
        let (w, h) = (CANVAS_W as usize * 2, CANVAS_H as usize * 2);
        let mut px = vec![0; w * h];
        render(&scene, View { scale: 2.0, origin: ORIGIN }, &mut px, w, h);
        let mid = ORIGIN.x as usize * 2;
        let solid = |x: usize, y: usize| px[y * w + x] >> 24 == 255;
        let crown = (0..).find(|&y| solid(mid, y)).unwrap();
        for side in [mid - 90..mid, mid + 1..mid + 90] {
            let tip = (0..).find(|&y| side.clone().any(|x| solid(x, y))).unwrap();
            let row = |t: f32| -> Vec<f32> { let y = tip + ((crown - tip) as f32 * t) as usize; side.clone().filter(|&x| solid(x, y)).map(|x| luma(px[y * w + x])).collect() };
            let dark = |t: f32| { let r = row(t); r.iter().filter(|&&l| l < 0.55).count() as f32 / r.len() as f32 };
            assert!((12..=44).contains(&(crown - tip)), "{} high", crown - tip);
            assert!(dark(0.25) > 0.35, "the tip is not dark");
            if behind { assert!(dark(0.75) > 0.55, "white at the back: {:.2}", dark(0.75)); } else { assert!(dark(1.0) < 0.3, "dark at the root: {:.2}", dark(1.0)); }
            // Halfway up a straight cone would be half as wide as at the root.
            let (a, b, c) = (row(0.12).len() as f32, row(0.45).len() as f32, row(0.78).len() as f32);
            assert!(b > (a + c) * 0.52, "its sides do not bulge: {a} {b} {c}");
        }
    }
}

/// A plume: thick to its blunt end, white where it leaves the body and dark only much further on.
#[test]
fn the_tail_of_a_ragdoll_is_a_thick_plume_that_darkens_slowly() {
    let c = mek();
    for act in [Act::Idle, Act::Run, Act::Sit, Act::Hold, Act::Dizzy, Act::Sleep] {
        let scene = build(&c, &pose(act, 0.2, 1.0), -0.3);
        let tail = &scene.parts.iter().find(|p| p.limbs.len() == 1 && p.decals.is_empty()).unwrap().limbs[0].cones;
        let tail: Vec<_> = tail.iter().take(1).chain(tail.windows(2).take_while(|k| k[0].b == k[1].a).map(|k| &k[1])).collect();
        let most = tail.iter().fold(0.0f32, |m, c| m.max(c.rb));
        assert!(most > 12.0 && tail.last().unwrap().rb > 0.7 * most && tail[0].ra < 0.75 * most, "{act:?}: {} at the root, {most} at most, {} at the end", tail[0].ra, tail.last().unwrap().rb);
        // The colour as it is drawn, tail alone, where each joint is.
        let mut alone = build(&c, &pose(act, 0.2, 1.0), -0.3);
        alone.parts.retain(|p| p.limbs.len() == 1 && p.decals.is_empty());
        alone.parts[0].form = None;
        let (w, h) = (CANVAS_W as usize * 2, CANVAS_H as usize * 2);
        let draw = |scene: &paw_core::raster::Scene| {
            let mut px = vec![0; w * h];
            render(scene, View { scale: 2.0, origin: ORIGIN }, &mut px, w, h);
            tail.iter().map(|q| luma(px[((CANVAS_H - ORIGIN.y - q.a.y) * 2.0) as usize * w + ((q.a.x + ORIGIN.x) * 2.0) as usize])).collect::<Vec<f32>>()
        };
        let seen = draw(&alone);
        // Against a tail that is as white as the body, for the light on it.
        alone.parts[0].paints.clear();
        for q in &mut alone.parts[0].limbs[0].cones { (q.ca, q.cb) = (c.coat.base, c.coat.base); }
        let shade: Vec<f32> = seen.iter().zip(draw(&alone)).map(|(a, b)| 1.0 - a / b).collect();
        let full = 1.0 - c.coat.pattern_color.luma() / c.coat.base.luma();
        let step = shade.windows(2).map(|k| (k[1] - k[0]) / full).fold(0.0, f32::max);
        let dark = shade.iter().position(|s| *s > 0.85 * full).unwrap_or(tail.len()) as f32 / tail.len() as f32;
        // Curled up, its end comes back to where it starts in the picture.
        let dark = if matches!(act, Act::Sit | Act::Sleep) { dark.min(0.9) } else { dark };
        assert!(shade[0] < 0.05 * full && (step < 0.4 || matches!(act, Act::Sit | Act::Sleep)) && (0.35..=0.9).contains(&dark.min(if matches!(act, Act::Hold | Act::Dizzy) { 0.9 } else { 1.0 })), "{act:?}: {:.2} at the root, steps of {step:.2}, dark at {dark:.2}", shade[0]);
    }
}

#[test]
fn the_mouth_of_a_ragdoll_is_thin_and_pale() {
    let mouth = |c: &Character| build(c, &pose(Act::Idle, 0.0, 1.0), -TAU / 4.0).parts.iter().flat_map(|p| &p.decals).filter_map(|d| if let Shape::Arc(w) = d.shape { Some((w, d.color.luma())) } else { None }).next().unwrap();
    let (thin, usual) = (mouth(&mek()), mouth(&Character::parse(include_str!("../../characters/som.toml")).unwrap()));
    assert!(thin.0 < 0.75 * usual.0 && thin.1 > usual.1 + 0.2, "{thin:?} against {usual:?}");
}

#[test]
fn a_ragdoll_is_white_all_over_the_back_of_its_head() {
    let mut c = mek();
    c.tail.shape = TailShape::Stub; // out of the way
    for act in [Act::Idle, Act::Run, Act::Sit] { for h in [TAU / 4.0, TAU / 4.0 - 0.7, TAU / 4.0 + 0.7] {
        let mut p = pose(act, 0.2, 1.0);
        (p.head_pitch, p.head_roll) = (0.0, 0.0);
        let (px, w, _) = big(&c, &p, h);
        let head = p.head.yaw(h);
        let row = (CANVAS_H - ORIGIN.y - head.z * 0.878 - head.y * 0.479 - 4.0) * 2.0;
        let mid = (ORIGIN.x + head.x) * 2.0;
        let dark = (0..px.len()).filter(|&i| { let (x, y) = ((i % w) as f32 - mid, (i / w) as f32 - row); x.abs() < 12.0 && y < 6.0 && y > -12.0 && luma(px[i]) < 0.6 }).count();
        assert!(dark < 4, "{act:?} heading {h}: {dark} dark pixels"); // the root of an ear
    } }
}

/// Beside the roots of the ears the skin falls away steeply behind the outline, and what lies there must not be taken for the face.
#[test]
fn the_patches_round_the_eyes_do_not_show_from_behind() {
    let mut c = mek();
    c.tail.shape = TailShape::Stub; // out of the way
    c.coat.pattern_color = paw_core::pack::Color::hex(0x00C000);
    for act in [Act::Idle, Act::Run, Act::Hold, Act::Sit, Act::Sleep] { for size in [1.0, 2.0, 4.0] {
        let mut p = pose(act, 0.2, 1.0);
        (p.head_pitch, p.head_roll, p.head_yaw) = (0.0, 0.0, 0.0);
        let h = TAU / 4.0;
        let (w, high) = ((CANVAS_W * size) as usize, (CANVAS_H * size) as usize);
        let mut px = vec![0; w * high];
        render(&build(&c, &p, h), View { scale: size, origin: ORIGIN }, &mut px, w, high);
        let head = p.head.yaw(h);
        let row = (CANVAS_H - ORIGIN.y - head.z * 0.878 - head.y * 0.479) * size;
        let green = px[..row as usize * w].iter().filter(|&&q| (q >> 8 & 255) as i32 > (q >> 16 & 255) as i32 + 12).count();
        assert_eq!(green, 0, "{act:?} at size {size}");
    } }
}

#[test]
fn the_ragdoll_widens_from_the_head_to_the_hips_without_a_neck() {
    // In front, sitting and holding on, as if a line were drawn around it from the crown down.
    for act in [Act::Sit, Act::Hold] {
        let scene = holding("mek", act, 0.0, -TAU / 4.0, &[0]);
        let mut whole = scene.2;
        whole.outline = 0.0;
        for p in &mut whole.parts { for (i, l) in p.limbs.iter_mut().enumerate() { if i > 0 { l.cones.clear(); } } }
        whole.parts.truncate(1);
        let (w, h) = (CANVAS_W as usize * 2, CANVAS_H as usize * 2);
        let mut px = vec![0; w * h];
        render(&whole, View { scale: 2.0, origin: ORIGIN }, &mut px, w, h);
        let wide: Vec<f32> = widths(&px, w).into_iter().skip_while(|v| *v == 0.0).take_while(|v| *v > 0.0).collect();
        let head = wide[..wide.len() / 3].iter().fold(0.0f32, |a, b| a.max(*b));
        let (mut most, mut pinch) = (0.0f32, 0.0f32);
        for v in &wide[..wide.len() * 3 / 4] { most = most.max(*v); pinch = pinch.max(1.0 - v / most); }
        let hips = wide[wide.len() / 2..].iter().fold(0.0f32, |a, b| a.max(*b));
        println!("PEAR {act:?}: head {head}, hips {hips}, pinch {pinch:.3}");
        assert!(pinch < 0.06 && hips >= 1.1 * head, "{act:?}: head {head}, hips {hips}, pinched by {pinch:.2}");
    }
}

#[test]
fn ragdoll_cheeks_run_down_into_the_body() {
    let c = Character::parse(include_str!("../../characters/mek.toml")).unwrap();
    for act in [Act::Idle, Act::Sit] {
        let mut p = pose(act, 0.0, 1.0);
        (p.head_roll, p.head_yaw) = (0.0, 0.0);
        let mut c = c.clone();
        c.tail.shape = TailShape::Stub;
        let (px, w, h) = big(&c, &p, -TAU / 4.0);
        let wide: Vec<i32> = (0..h).map(|y| (0..w).filter(|x| px[y * w + x] >> 24 > 200).count() as i32).collect();
        let top = (0..h).find(|&y| wide[y] > 0).unwrap();
        // From the widest part of the head to the chest, just above where the legs part.
        let cheeks = (top..top + 100).max_by_key(|&y| wide[y]).unwrap();
        let chest = ((CANVAS_H - ORIGIN.y - p.chest.z * 0.878 + p.chest.x * 0.479) * 2.0) as usize;
        let drop = (cheeks..chest).map(|y| wide[y] - wide[y + 1]).max().unwrap();
        assert!(drop <= 8, "{act:?}: the outline jumps in by {drop} pixels under the cheeks");
        let neck = (cheeks..chest).map(|y| wide[y]).min().unwrap();
        assert!(neck * 100 >= wide[cheeks] * 74, "{act:?}: neck {neck} under a head {} wide", wide[cheeks]);
    }
}

#[test]
fn ragdoll_white_ruff_is_not_a_patch_on_the_cheek() {
    let mut c = Character::parse(include_str!("../../characters/mek.toml")).unwrap();
    c.tail.shape = TailShape::Stub; // out of the way
    // Seen from the side: going down the head, once the fur has turned white it stays white.
    for h in [0.0, 0.4, TAU / 2.0, TAU / 2.0 - 0.4] { for act in [Act::Idle, Act::Sit] {
        let mut p = pose(act, 0.0, 1.0);
        (p.head_roll, p.head_yaw, p.head_pitch) = (0.0, 0.0, 0.0);
        let (px, w, _) = big(&c, &p, h);
        let head = p.head.yaw(h);
        let mid = ((CANVAS_H - ORIGIN.y - head.z * 0.878 - head.y * 0.479) * 2.0) as usize;
        for dx in [-24.0, -12.0, 0.0f32] {
            let x = ((ORIGIN.x + head.x + dx * h.cos().signum()) * 2.0) as usize;
            let mut white = false;
            for y in mid..mid + 56 {
                let red = px[y * w + x] >> 16 & 255;
                if red > 0xD8 { white = true; }
                assert!(!(white && red < 0xA0), "{act:?} heading {h:.1}: dark again at {dx}, {} below the middle", (y - mid) / 2);
            }
        }
    } }
}

#[test]
fn the_picture_does_not_depend_on_where_it_lies_in_the_window() {
    // Drawing works tile by tile. Moved by a few pixels the cat falls into other tiles and must look the same.
    for text in [include_str!("../../characters/som.toml"), include_str!("../../characters/mek.toml"), include_str!("../../characters/carrot.toml"), include_str!("../../characters/khaofang.toml")] {
        let c = Character::parse(text).unwrap();
        for act in [Act::Run, Act::Walk, Act::Sit] { for i in 0..6 {
            let scene = build(&c, &pose(act, act.length() * i as f32 / 6.0, 1.0), i as f32 * 1.1);
            let (w, h, s) = (400, 400, 1.5);
            let draw = |dx: f32, dy: f32| { let mut px = vec![0u32; w * h]; render(&scene, View { scale: s, origin: v2(ORIGIN.x + dx / s, ORIGIN.y + dy / s) }, &mut px, w, h); px };
            let (a, b) = (draw(0.0, 0.0), draw(5.0, 3.0));
            let (mut worst, mut seen) = ((0, 0, 0), 0);
            for y in 3..h { for x in 0..w - 5 {
                let (p, q) = (a[y * w + x], b[(y - 3) * w + x + 5]);
                let d = (0..4).map(|k| ((p >> (k * 8) & 255) as i32 - (q >> (k * 8) & 255) as i32).abs()).max().unwrap();
                if d > worst.0 { worst = (d, x, y); }
                if d > 8 { seen += 1; }
            } }
            // A torn ear root was 9 pixels, but up to 178 off.
            assert!(worst.0 <= 24 && seen <= 12, "{} {act:?} {i}: {seen} pixels change, by up to {} at {},{}", c.id, worst.0, worst.1, worst.2);
        } }
    }
}

#[test]
fn an_ordinary_cat_takes_a_smaller_picture() {
    let start = std::time::Instant::now();
    let r = room(&som());
    println!("{r:?} in {:?}", start.elapsed());
    assert!(r.w * r.h < 200.0 * 205.0, "{r:?}");
}

#[test]
fn floppy_ears_hang_from_a_round_head() {
    let mut c = som();
    c.ears.shape = EarShape::Floppy;
    for size in [0.8, 1.0, 1.3] {
        c.ears.size = size;
        let (px, w, h) = draw(&c, Act::Idle, 0.0, -TAU / 4.0);
        let wide = |y: usize| (0..w).filter(|x| px[y * w + x] >> 24 > 200).count();
        let top = (0..h).find(|&y| wide(y) > 0).unwrap();
        let most = (top..top + 60).map(wide).max().unwrap();
        assert!(wide(top + 10) * 100 < most * 66, "size {size}: flat on top, {} of {most}", wide(top + 10));
    }
}

#[test]
fn ears_can_have_a_colour_of_their_own() {
    for shape in [EarShape::Pointed, EarShape::Round, EarShape::Floppy, EarShape::Long] {
        let mut c = som();
        (c.coat.pattern, c.ears.shape, c.extras.collar) = (Pattern::Solid, shape, None); // a blue collar has much green in it
        let green = |c: &Character| draw(c, Act::Idle, 0.0, TAU / 4.0).0.iter().filter(|&&p| (p >> 8 & 255) as i32 > (p >> 16 & 255) as i32 + 40).count();
        assert_eq!(green(&c), 0);
        c.ears.color = Some(paw_core::pack::Color::hex(0x209030));
        assert!(green(&c) > 60, "{shape:?}: {}", green(&c));
    }
}

#[test]
fn a_stub_of_a_tail_sticks_out() {
    let mut c = som();
    c.tail.shape = TailShape::Stub;
    for act in [Act::Idle, Act::Sit, Act::Run] {
        let scene = build(&c, &pose(act, 0.0, 1.0), 0.0);
        let limbs = &scene.parts[0].limbs;
        let back = |l: &paw_core::raster::Limb| l.cones.iter().map(|c| (c.a.x - c.ra).min(c.b.x - c.rb)).fold(f32::MAX, f32::min);
        let (trunk, tail) = (back(&limbs[0]), back(limbs.last().unwrap()));
        assert!(trunk - tail > 5.0, "{act:?}: only {:.1}", trunk - tail);
    }
}

#[test]
fn a_dark_nose_leaves_no_smudge_on_the_cheeks() {
    // The same animal with a pink and with a dark nose: away from the nose the fur must stay as light.
    let mut c = som();
    (c.coat.pattern, c.extras.collar) = (Pattern::Solid, None);
    let (pink, w, _) = draw(&c, Act::Idle, 0.0, -TAU / 4.0);
    c.coat.nose = paw_core::pack::Color::hex(0x3A2622);
    let (dark, ..) = draw(&c, Act::Idle, 0.0, -TAU / 4.0);
    let luma = |p: u32| (((p >> 16 & 255) * 3 + (p >> 8 & 255) * 6 + (p & 255)) / 10) as i32;
    let drop = (0..pink.len()).filter(|i| ((i % w) as f32 - ORIGIN.x).abs() > 15.0).map(|i| luma(pink[i]) - luma(dark[i])).max().unwrap();
    assert!(drop < 10, "darker by {drop}");
}

#[test]
fn long_ears_grow_out_of_the_head_without_a_step() {
    let mut c = som();
    c.ears.shape = EarShape::Long;
    let scene = build(&c, &pose(Act::Idle, 0.0, 1.0), 0.0);
    let head = scene.parts.iter().find(|p| p.limbs.last().is_some_and(|l| l.tag)).unwrap();
    let skull = &head.limbs[0].cones[0];
    let gap = |p: paw_core::math::V3| { let d = skull.b - skull.a; let t = ((p - skull.a).dot(d) / d.dot(d)).clamp(0.0, 1.0); (p - skull.a - d * t).len() };
    let ears: Vec<_> = head.limbs.iter().filter(|l| l.tag).collect();
    assert_eq!(ears.len(), 2);
    for ear in ears {
        let root = &ear.cones[0];
        assert!(gap(root.a) + root.ra < skull.ra + 0.5, "the root stands {:.1} proud of the head", gap(root.a) + root.ra - skull.ra);
        // Where one piece meets the next the side must not turn sharply, or a line shows.
        let slope = |c: &paw_core::raster::Cone| ((c.rb - c.ra) / (c.b - c.a).len()).asin();
        for k in ear.cones.windows(2) { assert!((slope(&k[0]) - slope(&k[1])).abs() < 0.13, "a bend of {:.2}", slope(&k[0]) - slope(&k[1])); }
    }
}

/// An orange animal with a white belly, whose marks are blue so that they can be told from everything else.
fn marked(pattern: Pattern) -> Character {
    let hex = paw_core::pack::Color::hex;
    let mut c = som();
    (c.coat.pattern, c.coat.base, c.coat.belly, c.coat.pattern_color) = (pattern, hex(0xF08030), hex(0xFFFFFF), hex(0x2020C0));
    (c.eyes.color, c.extras.collar) = (hex(0x20A020), None);
    c
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Fur { Coat, White, Mark }
fn fur(c: paw_core::pack::Color) -> Fur { if c.b as i32 > c.r as i32 + 40 { Fur::Mark } else if c.b > 0xA0 { Fur::White } else { Fur::Coat } }
/// The colours of a leg from the body to the toes, or of the tail from the root to the tip.
fn along(c: &Character, limb: usize) -> Vec<Fur> {
    let scene = build(c, &pose(Act::Idle, 0.0, 1.0), 0.0);
    let limbs = &scene.parts[0].limbs;
    let limb = &limbs[limb.min(limbs.len() - 1)];
    std::iter::once(fur(limb.cones[0].ca)).chain(limb.cones.iter().map(|k| fur(k.cb))).collect()
}
const TAIL: usize = 99;
/// What lies on the face: `x` and `y` in units from the middle of the left eye of the picture, x away from the nose, y up.
fn face(c: &Character, x: f32, y: f32) -> Fur {
    let mut p = pose(Act::Idle, 0.0, 1.0);
    p.head_roll = 0.0;
    let (px, w, _) = big(c, &p, -TAU / 4.0);
    let iris = 0x20A020;
    let left: Vec<_> = (0..px.len()).filter(|&i| px[i] & 0xFF_FFFF == iris && i % w < ORIGIN.x as usize * 2).map(|i| (i % w, i / w)).collect();
    let mid = |v: Vec<usize>| (*v.iter().min().unwrap() + *v.iter().max().unwrap()) as f32 / 2.0;
    let (ex, ey) = (mid(left.iter().map(|e| e.0).collect()), mid(left.iter().map(|e| e.1).collect()));
    let q = px[(ey - y * 2.0) as usize * w + (ex - x * 2.0) as usize];
    assert!(q >> 24 == 255, "nothing at {x},{y}: {q:08x}, the eye is at {ex},{ey}");
    fur(paw_core::pack::Color::hex(q & 0xFF_FFFF))
}

#[test]
fn a_fox_wears_dark_socks_and_a_white_tip() {
    let c = marked(Pattern::Fox);
    for leg in 1..5 { let l = along(&c, leg); assert!(l[0] == Fur::Coat && l[l.len() - 3..].iter().all(|&f| f == Fur::Mark), "{l:?}"); }
    let tail = along(&c, TAIL);
    assert!(tail[..tail.len() * 3 / 4].iter().all(|&f| f == Fur::Coat) && *tail.last().unwrap() == Fur::White, "{tail:?}");
    // White cheeks below the eyes, orange forehead, and an orange bridge between the eyes.
    assert_eq!((face(&c, 11.0, -5.0), face(&c, 0.0, 13.0), face(&c, -12.5, 0.0)), (Fur::White, Fur::Coat, Fur::Coat));
}

#[test]
fn a_panda_has_dark_eyes_legs_and_shoulders() {
    let mut c = marked(Pattern::Panda);
    c.coat.base = paw_core::pack::Color::hex(0xF4F0E8);
    for leg in 1..5 { let l = along(&c, leg); assert!(l[2..].iter().all(|&f| f == Fur::Mark), "{l:?}"); }
    assert_eq!((face(&c, 9.0, -2.0), face(&c, 0.0, 16.0), face(&c, -13.0, 4.0)), (Fur::Mark, Fur::White, Fur::White));
    // From above along the back: dark over the shoulders, white over the hips.
    let mut p = pose(Act::Idle, 0.0, 1.0);
    p.head.z += 40.0;
    let (px, w, _) = big(&c, &p, 0.0);
    let back = |q: paw_core::math::V3| { let (x, y) = ((ORIGIN.x + q.x) * 2.0, (CANVAS_H - ORIGIN.y - q.z * 0.878 - 6.0) * 2.0); fur(paw_core::pack::Color::hex(px[y as usize * w + x as usize] & 0xFF_FFFF)) };
    assert_eq!((back(p.chest), back(p.hip)), (Fur::Mark, Fur::White));
}

#[test]
fn a_red_panda_has_a_ringed_tail_and_white_brows() {
    let c = marked(Pattern::RedPanda);
    for leg in 1..5 { let l = along(&c, leg); assert!(l[1..].iter().all(|&f| f == Fur::Mark), "{l:?}"); }
    let scene = build(&c, &pose(Act::Idle, 0.0, 1.0), 0.0);
    let light: Vec<bool> = scene.parts[0].limbs.last().unwrap().cones.iter().map(|k| k.cb.b > 0x58 && k.cb.r > 0xA0).collect();
    let turns = light.windows(2).filter(|w| w[0] != w[1]).count();
    assert!(turns >= 8, "only {turns} edges of rings");
    assert_eq!(*along(&c, TAIL).last().unwrap(), Fur::Mark);
    assert_eq!((face(&c, 1.0, 13.0), face(&c, 0.0, 21.0), face(&c, 10.0, -5.0)), (Fur::White, Fur::Coat, Fur::White));
}

#[test]
fn an_otter_is_pale_below_the_eyes() {
    let c = marked(Pattern::Otter);
    assert_eq!((face(&c, 11.0, -4.0), face(&c, -8.0, -8.0), face(&c, 0.0, 14.0), face(&c, -12.5, 6.0)), (Fur::White, Fur::White, Fur::Coat, Fur::Coat));
}

#[test]
fn a_siamese_has_a_dark_tail_from_the_root() {
    let tail = along(&marked(Pattern::Points), TAIL);
    assert!(tail[3..].iter().all(|&f| f == Fur::Mark), "{tail:?}");
}

#[test]
fn a_plume_stands_up_and_falls_forward_and_a_rudder_tapers() {
    let mut c = som();
    let mut tail = |shape: TailShape| { c.tail.shape = shape; build(&c, &pose(Act::Idle, 0.0, 1.0), 0.0).parts[0].limbs.last().unwrap().cones.clone() };
    let plume = tail(TailShape::Plume);
    let (root, end) = (plume[0].a, plume.last().unwrap().b);
    let back = plume.iter().map(|k| k.b.x).fold(f32::MAX, f32::min);
    assert!(end.x > back + 1.5 && end.y > root.y + 18.0, "from {root:?} by {back} to {end:?}");
    assert!(plume.iter().any(|k| k.rb > 11.0), "thick with fur");
    let rudder = tail(TailShape::Rudder);
    assert!(rudder[0].ra > 2.5 * rudder.last().unwrap().rb && rudder.windows(2).all(|k| k[0].rb >= k[1].rb), "thinner all the way");
}

#[test]
fn a_panda_is_dark_between_the_front_legs_too() {
    let mut c = marked(Pattern::Panda);
    c.coat.base = paw_core::pack::Color::hex(0xF4F0E8);
    let mut p = pose(Act::Idle, 0.0, 1.0);
    p.head.z += 40.0;
    let (px, w, _) = big(&c, &p, -TAU / 4.0);
    let row = ((CANVAS_H - ORIGIN.y - p.chest.z * 0.878 + p.chest.x * 0.479) * 2.0) as usize;
    for d in [0, 6, 12] { assert_eq!(fur(paw_core::pack::Color::hex(px[(row + d) * w + ORIGIN.x as usize * 2] & 0xFF_FFFF)), Fur::Mark, "{d} below the chest"); }
}

#[test]
fn a_dark_ear_does_not_smudge_the_cheeks_either() {
    // Nose and ears both dark: no grey on white cheeks.
    let hex = paw_core::pack::Color::hex;
    let mut c = marked(Pattern::Fox);
    (c.coat.base, c.coat.nose, c.coat.inner_ear) = (hex(0xF4F0E8), hex(0x2020C0), hex(0x404040));
    let scene = build(&c, &pose(Act::Idle, 0.0, 1.0), -TAU / 4.0);
    let blush: Vec<f32> = scene.parts.iter().flat_map(|p| &p.decals).filter(|d| d.alpha < 0.5).map(|d| d.color.luma()).collect();
    assert!(blush.len() == 2 && blush.iter().all(|&l| l > 0.5), "{blush:?}");
}

#[test]
fn ears_can_sit_low_on_the_sides() {
    let mut c = som();
    (c.ears.shape, c.ears.size) = (EarShape::Round, 0.7);
    let mut look = |low: f32| {
        c.ears.low = low;
        let scene = build(&c, &pose(Act::Idle, 0.0, 1.0), -TAU / 4.0);
        let head = scene.parts.iter().find(|p| p.limbs.last().is_some_and(|l| l.tag)).unwrap();
        let skull = head.limbs[0].cones[0];
        let ear = head.limbs.iter().filter(|l| l.tag).map(|l| l.cones[0]).max_by(|a, b| a.a.x.total_cmp(&b.a.x)).unwrap();
        (ear.a, ear.a.x + ear.ra - skull.a.x.max(skull.b.x) - skull.ra)
    };
    let ((high, _), (low, out)) = (look(0.0), look(1.0));
    assert!(low.y < high.y - 7.0 && low.x > high.x + 2.0, "from {high:?} to {low:?}");
    assert!(out > 1.0, "the ear must still stick out, not {out}");
}

#[test]
fn thick_tails_have_no_ribs() {
    // A tail of one colour: along its middle the light may only change slowly.
    for shape in [TailShape::Rudder, TailShape::Plume, TailShape::Fluffy, TailShape::Brush] {
        let mut c = marked(Pattern::Fox);
        (c.coat.belly, c.coat.pattern_color, c.tail.shape) = (c.coat.base, c.coat.base, shape);
        for heading in [TAU / 4.0 - 0.6, TAU / 4.0, TAU / 4.0 + 0.6] {
        let p = pose(Act::Idle, 0.0, 1.0);
        let (px, w, h) = big(&c, &p, heading);
        let scene = build(&c, &p, heading);
        let mut light = vec![];
        for k in &scene.parts[0].limbs.last().unwrap().cones { for i in 0..4 {
            let q = k.a + (k.b - k.a) * (i as f32 / 4.0);
            let (x, y) = (((ORIGIN.x + q.x) * 2.0) as usize, h - ((ORIGIN.y + q.y) * 2.0) as usize);
            light.push((px[y * w + x] >> 8 & 255) as i32);
        } }
        // How often it goes down and up again by more than the eye forgives.
        let (mut turns, mut way, mut far) = (0, 0, light[0]);
        for &g in &light { let d = g - far; if d.signum() == way || way == 0 { if d != 0 { (way, far) = (d.signum(), g); } } else if d.abs() >= 3 { turns += 1; (way, far) = (d.signum(), g); } }
        assert!(turns <= 3, "{shape:?} heading {heading:.1}: {turns} ribs");
        }
    }
}

/// The face seen straight from the front: the picture, and each pixel as fur, by units from the middle and from the ground.
fn front(c: &Character) -> impl Fn(f32, f32) -> Option<Fur> {
    let mut p = pose(Act::Idle, 0.0, 1.0);
    p.head_roll = 0.0;
    let (px, w, h) = big(c, &p, -TAU / 4.0);
    move |x, y| { let q = px[(h as f32 - (y + ORIGIN.y) * 2.0) as usize * w + ((x + ORIGIN.x) * 2.0) as usize]; (q >> 24 == 255).then(|| fur(paw_core::pack::Color::hex(q & 0xFF_FFFF))) }
}
/// Where the middle of the skull is in that picture.
fn skull(c: &Character) -> paw_core::raster::Cone {
    let mut p = pose(Act::Idle, 0.0, 1.0);
    p.head_roll = 0.0;
    build(c, &p, -TAU / 4.0).parts.iter().find(|p| p.limbs.last().is_some_and(|l| l.tag)).unwrap().limbs[0].cones[0]
}
fn halves(from: f32, to: f32) -> impl DoubleEndedIterator<Item = f32> { (0..((to - from) * 2.0) as i32).map(move |i| from + i as f32 / 2.0) }

#[test]
fn a_siamese_mask_is_one_oval() {
    let mut c = marked(Pattern::Points);
    c.ears.color = Some(c.coat.base);
    let (at, mid) = (front(&c), skull(&c).a.y);
    // The highest dark spot over every step from cheek to cheek: up once, down once.
    let top: Vec<f32> = halves(-28.0, 28.0).filter_map(|x| halves(mid - 14.0, mid + 26.0).rfind(|&y| at(x, y) == Some(Fur::Mark))).collect();
    let (mut turns, mut way, mut far) = (0, 0.0, top[0]);
    for &y in &top { let d: f32 = y - far; if way == 0.0 || d * way > 0.0 { if d != 0.0 { (way, far) = (d.signum(), y); } } else if d.abs() >= 1.0 { turns += 1; (way, far) = (d.signum(), y); } }
    assert!(turns <= 1, "{turns} humps: {top:?}");
    assert!((36..=54).contains(&(top.len() / 2)), "{} units wide", top.len() / 2);
}

#[test]
fn a_mouth_can_be_left_out_in_every_move() {
    let mut c = marked(Pattern::Points);
    let mut arcs = |mouth: bool| { c.head.mouth = mouth; Act::ALL.map(|act| build(&c, &pose(act, act.length() * 0.35, 1.0), -TAU / 4.0).parts.iter().flat_map(|p| &p.decals).filter(|d| d.v.len() > 0.5 && matches!(d.shape, Shape::Arc(w) if w < 1.4) && d.color != paw_core::pack::Color::hex(0x2E2430) || d.color == paw_core::pack::Color::hex(0xA8454B)).count()) };
    let (with, without) = (arcs(true), arcs(false));
    assert!(with[0] == 2 && with.contains(&3) && without.iter().all(|&n| n == 0), "{with:?} {without:?}");
}

#[test]
fn a_panda_patch_is_one_clean_shape() {
    let mut c = marked(Pattern::Panda);
    c.coat.base = paw_core::pack::Color::hex(0xF4F0E8);
    let (at, mid) = (front(&c), skull(&c).a.y);
    // Every spot of the patch, the eye in it included.
    let mut spots = vec![];
    for y in halves(mid - 24.0, mid + 6.0) {
        let row: Vec<_> = halves(-34.0, -3.0).filter(|&x| at(x, y) == Some(Fur::Mark)).collect();
        if let (Some(&from), Some(&to)) = (row.first(), row.last()) { spots.extend(halves(from, to + 0.5).map(|x| (x, y))); }
    }
    // An oval fills all the room that its spread gives it; anything with a bite, a hump or a second piece is more spread out than that.
    let n = spots.len() as f32;
    let (mx, my) = (spots.iter().map(|s| s.0).sum::<f32>() / n, spots.iter().map(|s| s.1).sum::<f32>() / n);
    let spread = |f: &dyn Fn(f32, f32) -> f32| spots.iter().map(|s| f(s.0 - mx, s.1 - my)).sum::<f32>() / n;
    let (xx, yy, xy) = (spread(&|x, _| x * x), spread(&|_, y| y * y), spread(&|x, y| x * y));
    let full = n * 0.25 / (4.0 * std::f32::consts::PI * (xx * yy - xy * xy).sqrt());
    assert!(n > 800.0 && full > 0.994, "{n} spots, {full}");
    let scene = build(&c, &pose(Act::Idle, 0.0, 1.0), -TAU / 4.0);
    assert!(scene.parts.iter().flat_map(|p| &p.decals).all(|d| d.alpha > 0.5), "no blush over the patches");
}

#[test]
fn red_panda_cheeks_are_bands_that_follow_the_jaw() {
    let c = marked(Pattern::RedPanda);
    let (at, mid) = (front(&c), skull(&c).a.y);
    // From the outside in, beside and below the eye: white, no wider than a band, then rust again.
    let band = |y: f32| { let row: Vec<_> = halves(-40.0, -8.0).filter_map(|x| at(x, mid + y)).skip(4).collect(); let from = row.iter().position(|&f| f == Fur::White)?; let n = row[from..].iter().take_while(|&&f| f == Fur::White).count(); Some((from, n, row.get(from + n).copied())) };
    let beside = band(-4.0).unwrap();
    assert!(beside.0 <= 8 && (4..=16).contains(&beside.1) && beside.2 == Some(Fur::Coat), "beside the eye: {beside:?}");
    // White and rust are all there is: no third colour that looks like a stain.
    let scene = build(&c, &pose(Act::Idle, 0.0, 1.0), -TAU / 4.0);
    let head = scene.parts.iter().find(|p| p.limbs.last().is_some_and(|l| l.tag)).unwrap();
    assert!(head.paints.iter().filter(|p| !p.tagged).all(|p| p.color == c.coat.base || p.color == c.coat.belly), "{:?}", head.paints.iter().map(|p| p.color).collect::<Vec<_>>());
    for y in [-8.0, -12.0, -16.0] { assert!(band(y).is_some_and(|b| b.0 <= 10), "broken off at {y}: {:?}", band(y)); }
}

#[test]
fn a_brush_is_thick_to_the_end() {
    let mut c = som();
    let mut radii = |shape: TailShape| { c.tail.shape = shape; let t = build(&c, &pose(Act::Idle, 0.0, 1.0), 0.0); let k = &t.parts[0].limbs.last().unwrap().cones; (k.iter().map(|k| k.rb).fold(0.0, f32::max), k.last().unwrap().rb) };
    let ((fluffy, _), (thick, tip)) = (radii(TailShape::Fluffy), radii(TailShape::Brush));
    assert!(thick > fluffy * 1.1 && tip > thick * 0.7, "{thick} at most, {tip} at the end");
}

#[test]
fn a_thick_neck_runs_from_the_head_into_the_body() {
    let mut c = som();
    c.extras.collar = None;
    let mut waist = |neck: f32| {
        c.body.neck = neck;
        let (px, w, h) = big(&c, &pose(Act::Idle, 0.0, 1.0), TAU / 4.0);
        let head = skull(&c);
        let wide = |y: f32| { let row = (h as f32 - (y + ORIGIN.y) * 2.0) as usize; (0..w).filter(|x| px[row * w + x] >> 24 == 255).count() as f32 / 2.0 };
        // From the middle of the head to the top of the legs.
        halves(16.0, head.a.y).map(wide).fold(f32::MAX, f32::min) / wide(head.a.y)
    };
    let (thin, thick) = (waist(0.0), waist(1.0));
    assert!(thin < 0.55 && thick > 0.6, "{thin} then {thick}");
}

#[test]
fn a_thick_neck_leaves_no_line_under_the_head() {
    let mut c = Character::parse("format = 1\nid = \"a\"\nname = \"A\"\n[body]\nneck = 1.0\n[coat]\nbase = \"#C08040\"\nbelly = \"#C08040\"\n").unwrap();
    c.tail.shape = TailShape::Stub;
    // Down the back from the head to the hips: the sharpest dark line, against the fur four units above and below it.
    let mut fold = |neck: f32| {
        c.body.neck = neck;
        let (px, w, h) = big(&c, &pose(Act::Idle, 0.0, 1.0), TAU / 4.0);
        let line: Vec<i32> = halves(18.0, skull(&c).a.y).map(|y| (px[(h as f32 - (y + ORIGIN.y) * 2.0) as usize * w + ORIGIN.x as usize * 2] >> 8 & 255) as i32).collect();
        line.windows(17).map(|k| k[0].min(k[16]) - k[8]).max().unwrap()
    };
    let (thin, thick) = (fold(0.0), fold(1.0));
    assert!(thin >= 8 && thick <= 3, "{thin} then {thick}");
}

#[test]
fn a_tucked_head_sits_in_the_body() {
    let mut c = som();
    let straight = skull(&c).a.y;
    c.head.tuck = 1.0;
    assert!(skull(&c).a.y < straight - 12.0);
}

#[test]
fn a_snout_sticks_out_of_the_face() {
    let mut c = som();
    let mut nose = |snout: f32| {
        c.head.snout = snout;
        let nose = build(&c, &pose(Act::Idle, 0.0, 1.0), -TAU / 4.0).parts.iter().flat_map(|p| &p.decals).filter(|d| d.color == c.coat.nose && d.alpha == 1.0).map(|d| d.u.len()).fold(0.0f32, f32::max);
        let mut p = pose(Act::Idle, 0.0, 1.0);
        (p.head_yaw, p.head_pitch) = (0.5, 0.0); // straight ahead, without the glance to the viewer
        let scene = build(&c, &p, 0.0);
        let head = scene.parts.iter().find(|p| p.limbs.last().is_some_and(|l| l.tag)).unwrap();
        let reach = |l: &paw_core::raster::Limb| l.cones.iter().map(|k| (k.a.x + k.ra).max(k.b.x + k.rb)).fold(f32::MIN, f32::max);
        (reach(&head.limbs[1]) - reach(&head.limbs[0]), nose)
    };
    let ((flat, small), (out, large)) = (nose(0.0), nose(1.0));
    assert!(out > flat + 3.5 && large > small * 1.3, "{flat} {small} then {out} {large}");
}

#[test]
fn bead_eyes_are_small_and_round_but_still_smile() {
    let mut c = som();
    let mut eye = |shape: EyeShape, act: Act| {
        c.eyes.shape = shape;
        let mut p = pose(act, act.length() * 0.35, 1.0);
        p.head_roll = 0.0;
        build(&c, &p, -TAU / 4.0).parts.iter().flat_map(|p| &p.decals).filter(|d| d.color == paw_core::pack::Color::hex(0x2E2430)).map(|d| (d.u.len(), d.v.len())).fold((0.0f32, 0.0f32), |a, b| (a.0.max(b.0), a.1.max(b.1)))
    };
    let (big, bead) = (eye(EyeShape::Big, Act::Idle), eye(EyeShape::Bead, Act::Idle));
    assert!((0.5..0.7).contains(&(bead.0 / big.0)) && bead.1 / bead.0 < 1.15, "{big:?} then {bead:?}");
    let (big, bead) = (eye(EyeShape::Big, Act::Sleep), eye(EyeShape::Bead, Act::Sleep));
    assert!(bead.0 > big.0 * 0.7, "closed: {big:?} then {bead:?}");
}

#[test]
fn long_fur_on_a_thick_neck_has_a_ragged_outline() {
    let mut c = Character::parse("format = 1\nid = \"a\"\nname = \"A\"\n[body]\nneck = 1.0\n[head]\ntuck = 0.85\n[tail]\nshape = \"stub\"\n").unwrap();
    let mut locks = |fluff: f32| {
        c.coat.fluff = fluff;
        let (px, w, h) = big(&c, &pose(Act::Idle, 0.0, 1.0), -TAU / 4.0);
        let edge: Vec<i32> = halves(8.0, 50.0).map(|y| (0..w).rev().find(|x| px[(h as f32 - (y + ORIGIN.y) * 2.0) as usize * w + x] >> 24 == 255).unwrap_or(0) as i32).collect();
        // A lock is a place that sticks out beyond what is three units above and below it.
        edge.windows(13).filter(|k| k[6] == *k.iter().max().unwrap() && k[6] - k[0].max(k[12]) >= 2).count()
    };
    let (smooth, furry) = (locks(0.0), locks(1.0));
    assert!(smooth == 0 && furry >= 3, "{smooth} then {furry}");
}

#[test]
fn the_otter_is_one_curve_from_the_head_to_the_hips() {
    let mut c = Character::parse(include_str!("../../characters/plathu.toml")).unwrap();
    c.tail.shape = TailShape::Stub;
    let mid = skull(&c).a.y;
    let mut p = pose(Act::Idle, 0.0, 1.0);
    p.head_roll = 0.0;
    let (px, w, h) = big(&c, &p, -TAU / 4.0);
    // How wide the outline is, from below the ears to where the legs begin.
    let widths: Vec<usize> = halves(14.0, mid - 2.0).map(|y| { let row = (h as f32 - (y + ORIGIN.y) * 2.0) as usize * w; px[row..row + w].iter().filter(|&&q| q >> 24 == 255).count() }).rev().collect();
    let head = widths[0] as f32;
    let least = *widths.iter().min().unwrap() as f32;
    assert!(least >= 0.9 * head, "the head is {head} wide, further down it is {least}: {widths:?}");
}

/// The upper outline of the otter from the back of its head to the middle of its tail: how steeply it falls, in degrees, every half unit.
fn back_line(c: &Character, act: Act, t: f32, heading: f32) -> Vec<f32> {
    let p = pose(act, act.length() * t, 1.0);
    let (px, w, h) = big(c, &p, heading);
    let scene = build(c, &p, heading);
    let head = scene.parts.iter().find(|p| p.limbs.last().is_some_and(|l| l.tag)).unwrap().limbs[0].cones[0];
    let tail = &scene.parts[1].limbs[0].cones;
    let (from, to) = (head.a.x, tail[tail.len() / 2].a.x);
    let steps = ((from - to).abs() * 2.0) as i32;
    let top: Vec<f32> = (0..=steps).map(|i| { let x = from + (to - from).signum() * i as f32 / 2.0; (0..h).find(|y| px[y * w + ((x + ORIGIN.x) * 2.0) as usize] >> 24 == 255).map_or(0.0, |y| (h - y) as f32 / 2.0) }).collect();
    top.windows(13).map(|k| ((k[..4].iter().sum::<f32>() - k[9..].iter().sum::<f32>()) / 4.0 / 4.5).atan().to_degrees()).collect()
}
#[test]
fn the_back_of_the_otter_is_one_hollow_curve() {
    let c = Character::parse(include_str!("../../characters/plathu.toml")).unwrap();
    let mut bad = vec![];
    // From both sides, and from both sides half behind.
    for heading in [0.0, TAU / 2.0, 0.6, TAU / 2.0 - 0.6] { for (act, t) in [(Act::Idle, 0.0), (Act::Walk, 0.0), (Act::Walk, 0.5)] {
        let line = back_line(&c, act, t, heading);
        // Six units on it never points more than so many degrees elsewhere: no corner.
        let corner = line.windows(13).map(|k| k[0] - k[12]).fold(0.0, f32::max);
        // From its steepest place on it only flattens out: no hump.
        let steep = (0..line.len()).max_by(|&a, &b| line[a].total_cmp(&line[b])).unwrap();
        let (mut low, mut hump) = (f32::MAX, 0.0f32);
        for &a in &line[steep..] { low = low.min(a); hump = hump.max(a - low); }
        if corner > 26.0 || hump > 15.0 { bad.push(format!("{act:?} {t} heading {heading:.1}: corner {corner:.0}, hump {hump:.0}")); }
    } }
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn the_otter_has_no_blush_over_the_edge_of_its_pale_fur() {
    let c = Character::parse(include_str!("../../characters/plathu.toml")).unwrap();
    let scene = build(&c, &pose(Act::Idle, 0.0, 1.0), -TAU / 4.0);
    assert!(scene.parts.iter().flat_map(|p| &p.decals).all(|d| d.alpha > 0.5));
}

#[test]
fn the_pale_fur_of_an_otter_stays_below_its_eyes() {
    let mut c = Character::parse(include_str!("../../characters/plathu.toml")).unwrap();
    (c.coat.base, c.coat.belly) = (paw_core::pack::Color::hex(0x2020C0), paw_core::pack::Color::hex(0xFFFFFF));
    c.coat.inner_ear = c.coat.base;
    let (px, w, _) = big(&c, &pose(Act::Idle, 0.0, 1.0), -TAU / 8.0);
    // Straight above each eye, three units up, there is brown fur and no white.
    let ink = |q: u32| q >> 24 == 255 && (q >> 16 & 255) < 0x40 && (q & 255) < 0x40;
    let first = px.iter().position(|&q| ink(q)).unwrap() / w;
    let above: Vec<u32> = (0..w).filter_map(|x| (first..first + 16).find(|y| ink(px[y * w + x])).map(|y| px[(y - 6) * w + x])).collect();
    let white = above.iter().filter(|&&q| (q >> 16 & 255) > 0xB0).count();
    assert!(above.len() > 15 && white == 0, "{white} of {}", above.len());
}

#[test]
fn the_pale_throat_of_an_otter_never_lands_on_its_front_legs() {
    let mut c = Character::parse(include_str!("../../characters/plathu.toml")).unwrap();
    (c.coat.base, c.coat.belly) = (paw_core::pack::Color::hex(0x2020C0), paw_core::pack::Color::hex(0xFFFFFF));
    let mut seen = 0;
    for act in Act::ALL { for i in 0..8 { for heading in [-TAU / 4.0, -TAU / 8.0] {
        let mut scene = build(&c, &pose(act, act.length() * i as f32 / 8.0, 1.0), heading);
        scene.parts.truncate(1); // the head would only hide the legs
        let (px, w, h) = { let (w, h) = (CANVAS_W as usize * 2, CANVAS_H as usize * 2); let mut px = vec![0; w * h]; render(&scene, View { scale: 2.0, origin: ORIGIN }, &mut px, w, h); (px, w, h) };
        for leg in 1..3 { let cones = &scene.parts[0].limbs[leg].cones; for k in &cones[cones.len() - 3..] {
            let (x, y) = ((k.b.x + ORIGIN.x) * 2.0, h as f32 - (k.b.y + ORIGIN.y) * 2.0);
            let q = px[y as usize * w + x as usize];
            // The nearest thing at this spot must be the leg itself.
            let deeper = scene.parts[0].limbs.iter().enumerate().filter(|l| l.0 != leg).flat_map(|l| &l.1.cones).all(|o| { let m = (o.a + o.b) * 0.5; m.z + o.ra.max(o.rb) < k.b.z + k.rb || paw_core::math::v2(m.x - k.b.x, m.y - k.b.y).len() > o.ra.max(o.rb) + (o.a - o.b).len() * 0.5 });
            if deeper { seen += 1; assert!((q >> 16 & 255) < 0x70, "{act:?} {i}, leg {leg} at heading {heading}: {q:08x}"); }
        } }
    } } }
    assert!(seen > 200, "only {seen} spots");
}

#[test]
fn the_otter_is_slender_with_a_low_tail() {
    let c = Character::parse(include_str!("../../characters/plathu.toml")).unwrap();
    let scene = build(&c, &pose(Act::Idle, 0.0, 1.0), 0.0);
    let (trunk, tail) = (&scene.parts[0].limbs[0].cones, &scene.parts[1].limbs[0].cones);
    let rump = trunk[1]; // the first is the skull
    // From the side, in the picture: its body is well longer than the waist is thick.
    let (px, w, h) = big(&c, &pose(Act::Idle, 0.0, 1.0), 0.0);
    let column = |x: f32| (0..h).filter(|y| px[y * w + ((x + ORIGIN.x) * 2.0) as usize] >> 24 == 255).count() as f32 / 2.0;
    let front = trunk.iter().map(|k| (k.a.x + k.ra).max(k.b.x + k.rb)).fold(0.0, f32::max);
    let long = front - (rump.a.x - rump.ra);
    let waist = halves(rump.a.x, 0.0).map(column).fold(f32::MAX, f32::min);
    assert!(waist < 40.0 && long / waist > 1.65, "{long} long and {waist} thick");
    // And the tail trails behind instead of standing up like that of a dog.
    let (root, tip) = (tail[0].a, tail.last().unwrap().b);
    let back = trunk[1..5].iter().map(|k| k.a.y + k.ra).fold(0.0, f32::max);
    assert!(tip.y < back && root.x - tip.x > 25.0, "from {root:?} to {tip:?}, back at {back}");
}

/// The otter without eyes, ears and outline, brown as blue and pale as white, and which half units of the picture are pale.
fn pale(act: Act, t: f32, heading: f32, legs: bool) -> (Vec<bool>, usize) {
    let mut c = Character::parse(include_str!("../../characters/plathu.toml")).unwrap();
    (c.coat.base, c.coat.belly) = (paw_core::pack::Color::hex(0x2020C0), paw_core::pack::Color::hex(0xFFFFFF));
    c.coat.inner_ear = c.coat.base;
    let mut scene = build(&c, &pose(act, act.length() * t, 1.0), heading);
    scene.outline = 0.0;
    for p in &mut scene.parts { p.decals.clear(); }
    if !legs { for l in &mut scene.parts[0].limbs[1..3] { l.cones.clear(); } }
    let (w, h) = (CANVAS_W as usize * 2, CANVAS_H as usize * 2);
    let mut px = vec![0; w * h];
    render(&scene, View { scale: 2.0, origin: ORIGIN }, &mut px, w, h);
    (px.iter().map(|q| q >> 24 == 255 && (q >> 16 & 255) > 0x70).collect(), w)
}

#[test]
fn the_front_legs_of_the_otter_never_cover_or_colour_its_pale_throat() {
    let acts = [Act::Idle, Act::Walk, Act::Run, Act::TapLeft, Act::TapRight, Act::TapBoth, Act::Hold, Act::Sit, Act::Purr, Act::Stretch, Act::Dizzy]; // asleep it lies with its chin on its paws
    let bad: Vec<String> = std::thread::scope(|s| acts.map(|act| s.spawn(move || {
        let mut bad = vec![];
        for i in 0..8 { for heading in [-1.57, -1.1, -0.65, -2.2] {
            let ((with, _), (without, _)) = (pale(act, i as f32 / 8.0, heading, true), pale(act, i as f32 / 8.0, heading, false));
            let (hidden, stained) = with.iter().zip(&without).fold((0, 0), |n, (a, b)| (n.0 + (!a && *b) as i32, n.1 + (*a && !b) as i32));
            // Of some 1500 half units: a paw may pass before the far edge of a cheek.
            // Fallen over it lies on them.
            if (hidden > 40 && act != Act::Dizzy) || stained > 12 { bad.push(format!("{act:?} {i} {heading}: {hidden} hidden, {stained} stained")); }
        } }
        bad
    })).into_iter().flat_map(|t| t.join().unwrap()).collect());
    assert!(bad.is_empty(), "{} {:#?}", bad.len(), bad);
}

#[test]
fn the_pale_fur_of_the_otter_is_one_round_shape() {
    let mut bad = vec![];
    for (act, t) in [(Act::Idle, 0.0), (Act::Sit, 0.2), (Act::Hold, 0.2), (Act::Walk, 0.25), (Act::TapRight, 0.3)] { for heading in [-1.57, -1.1, -0.65, -0.3] {
        let (px, w) = pale(act, t, heading, true);
        // Its left edge from where it is widest on the cheek down to its lowest point.
        let edge: Vec<(f32, f32)> = px.chunks(w).enumerate().filter_map(|(y, row)| row.iter().position(|&q| q).map(|x| (x as f32 / 2.0, y as f32 / 2.0))).collect();
        let widest = (0..edge.len()).min_by(|&a, &b| edge[a].0.total_cmp(&edge[b].0)).unwrap();
        let edge = &edge[widest..];
        // How far it bends in between any two of its points, against a line from one to the other.
        let mut dent = 0.0f32;
        for i in 0..edge.len() { for k in i + 2..edge.len() { for j in i + 1..k {
            let ((ax, ay), (bx, by), (x, y)) = (edge[i], edge[k], edge[j]);
            dent = dent.max((x - (ax + (bx - ax) * (y - ay) / (by - ay))) / (1.0 + ((bx - ax) / (by - ay)).powi(2)).sqrt());
        } } }
        if dent > 1.0 { bad.push(format!("{act:?} {heading}: {dent:.1}")); }
    } }
    assert!(bad.is_empty(), "{bad:?}");
}

#[test]
fn the_shoulder_of_the_otter_has_no_lumps() {
    let mut c = Character::parse(include_str!("../../characters/plathu.toml")).unwrap();
    c.coat.belly = c.coat.base;
    let mut bad = vec![];
    for act in [Act::Idle, Act::Walk, Act::Run] { for heading in [0.0, -TAU / 2.0, -2.5, -2.8, 0.6, -0.3] {
        let mut scene = build(&c, &pose(act, act.length() * 0.2, 1.0), heading);
        for p in &mut scene.parts { p.decals.clear(); p.limbs.retain(|l| !l.tag); }
        for l in &mut scene.parts[0].limbs[1..5] { l.cones.clear(); }
        if scene.parts[1].limbs.len() == 1 { scene.parts.remove(1); } // the tail
        // Between the head and the hips, where the body is widest.
        let skull = scene.parts.iter().map(|p| p.limbs[0].cones[0]).max_by(|a, b| (a.a.y + a.ra).total_cmp(&(b.a.y + b.ra))).unwrap().a;
        let near = |x: usize, y: usize| { let (x, y) = (x as f32 / 2.0 - ORIGIN.x, CANVAS_H - y as f32 / 2.0 - ORIGIN.y); let q = paw_core::math::v2(x - skull.x * 0.1, y - (skull.y - 19.0)).len(); q < 15.0 };
        let (w, h) = (CANVAS_W as usize * 2, CANVAS_H as usize * 2);
        let mut px = vec![0; w * h];
        render(&scene, View { scale: 2.0, origin: ORIGIN }, &mut px, w, h);
        let inside = |x: usize, y: usize| px[y * w + x] >> 24 == 255 && (px[y * w + x] >> 8 & 255) < 0xB0;
        let light = |x: usize, y: usize| (px[y * w + x] >> 8 & 255) as i32;
        // The sharpest dark or bright line anywhere on the fur, against what is four units to both sides of it.
        let (mut worst, mut at) = (0, (0, 0));
        for y in 20..h - 20 { for x in 20..w - 20 {
            if !near(x, y) || (-16i32..=16).step_by(2).any(|k| !inside((x as i32 + k) as usize, y) || !inside(x, (y as i32 + k) as usize)) { continue; }
            for (dx, dy) in [(8, 0), (0, 8)] {
                let (a, m, b) = (light(x - dx as usize, y - dy as usize), light(x, y), light(x + dx as usize, y + dy as usize));
                let line = (a.min(b) - m).max(m - a.max(b));
                if line > worst { (worst, at) = (line, (x / 2, y / 2)); }
            }
        } }
        if worst > 7 { bad.push(format!("{act:?} {heading:.1}: {worst} at {at:?}")); }
    } }
    assert!(bad.is_empty(), "{bad:?}");
}

/// How long the outline is against how wide, whichever way it lies.
fn lankiness(c: &Character, p: &paw_core::motion::Pose, heading: f32) -> f32 {
    let mut scene = build(c, p, heading);
    scene.parts.iter_mut().for_each(|p| p.limbs.retain(|l| !l.tag)); // pointed ears may stick out
    let spots: Vec<_> = scene.parts.iter().flat_map(|p| &p.limbs).flat_map(|l| &l.cones).flat_map(|k| [(k.a, k.ra), (k.b, k.rb)]).collect();
    let spans: Vec<f32> = (0..18).map(|i| { let (s, k) = (i as f32 * TAU / 36.0).sin_cos(); let at = |q: paw_core::math::V3| q.x * k + q.y * s; spots.iter().map(|q| at(q.0) + q.1).fold(f32::MIN, f32::max) - spots.iter().map(|q| at(q.0) - q.1).fold(f32::MAX, f32::min) }).collect();
    spans.iter().copied().fold(0.0, f32::max) / spans.iter().copied().fold(f32::MAX, f32::min)
}
#[test]
fn an_otter_rolls_as_a_ball_too() {
    let c = Character::parse(include_str!("../../characters/plathu.toml")).unwrap();
    let mut bad = vec![];
    for i in 5..=14 { for heading in [-0.65, 0.0, -2.5] {
        let p = pose(Act::Roll, Act::Roll.length() * i as f32 / 20.0, 1.0);
        let (cat, otter) = (lankiness(&som(), &p, heading), lankiness(&c, &p, heading));
        if otter > 1.35 { bad.push(format!("{i} {heading}: {otter:.2}, a cat {cat:.2}")); }
    } }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// A fat tail wraps around the ball like any other instead of sticking out of it, and gets there and back without a leap.
#[test]
fn a_ragdoll_rolls_with_its_tail_around_it() {
    let c = Character::parse(include_str!("../../characters/mek.toml")).unwrap();
    let mut bad = vec![];
    for heading in [-TAU / 4.0, -0.65, 0.0, 0.9, TAU / 4.0, -2.5] {
        let at = |i: usize| pose(Act::Roll, Act::Roll.length() * i as f32 / 60.0, 1.0);
        for i in 15..=42 {
            let long = lankiness(&c, &at(i), heading);
            if long > 1.35 { bad.push(format!("{i} {heading:.2}: {long:.2}")); }
        }
        // Seen from the animal itself, which goes over once, the tip of the tail wanders and never jumps.
        let tip = |i: usize| { let mut p = at(i); (p.tip, p.lift) = (0.0, 0.0); let s = build(&c, &p, heading); let t = s.parts.iter().find(|p| p.limbs.len() == 1).unwrap(); t.limbs[0].cones.last().unwrap().b };
        let steps: Vec<f32> = [0.0].into_iter().chain((0..60).map(|i| (tip(i + 1) - tip(i)).len())).chain([0.0]).collect();
        for (i, s) in steps.windows(2).enumerate() { if (s[1] - s[0]).abs() > 7.0 { bad.push(format!("{i} {heading:.2}: the tip leaps, {:.1} after {:.1}", s[1], s[0])); } }
    }
    assert!(bad.is_empty(), "{} {:#?}", bad.len(), &bad[..bad.len().min(12)]);
}

/// Only a ball of fur that holds on or lies on its back has legs in which its ruff fades out, and only the front ones.
/// How many half units of the legs are pale with the paint of the chest and belly. The colour of the legs themselves does not count.
fn belly_on_legs(id: &str, act: Act, t: f32, heading: f32) -> usize {
    use paw_core::pack::Color;
    let mut c = Character::parse(&std::fs::read_to_string(format!("{}/../characters/{id}.toml", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap();
    c.extras.collar = None; // it may be as red as the legs are here
    let (blue, white, red) = (Color::hex(0x2020C0), Color::hex(0xFFFFFF), Color::hex(0xE02020));
    let mut draw = |belly: Color, leg: Color, paint: bool| {
        (c.coat.base, c.coat.pattern_color, c.coat.inner_ear, c.coat.belly) = (blue, blue, blue, belly);
        let mut scene = build(&c, &pose(act, act.length() * t, 1.0), heading);
        scene.outline = 0.0;
        for p in &mut scene.parts { p.decals.clear(); }
        if !paint { scene.parts[0].paints.clear(); }
        let fades = c.body.neck > 0.0 && c.coat.fluff > 0.0 && matches!(act, Act::Hold | Act::Dizzy);
        for l in &mut scene.parts[0].limbs[if fades { 3..5 } else { 1..5 }] { for k in &mut l.cones { (k.ca, k.cb) = (leg, leg); } }
        let (w, h) = (CANVAS_W as usize * 2, CANVAS_H as usize * 2);
        let mut px = vec![0; w * h];
        render(&scene, View { scale: 2.0, origin: ORIGIN }, &mut px, w, h);
        px
    };
    let (legs, painted) = (draw(blue, red, false), draw(white, blue, true));
    let part = |q: &u32, by: u32| (q >> by & 255) as i32;
    // Clearly the leg, not where it grows out of the body.
    legs.iter().zip(&painted).filter(|(l, q)| part(l, 16) > part(l, 0) * 4 && part(l, 16) > 0x60 && part(q, 16) > 0x70).count()
}

#[test]
fn the_pale_belly_never_colours_a_leg() {
    let acts = [Act::Idle, Act::Walk, Act::Run, Act::TapLeft, Act::TapRight, Act::TapBoth, Act::Hold, Act::Sit, Act::Purr, Act::Stretch, Act::Sleep, Act::Dizzy];
    let ids = ["som", "mek", "muek", "kuki", "pui", "pearl", "khaofang", "carrot", "koko", "salapao", "obchoei", "plathu"];
    let bad: Vec<String> = std::thread::scope(|s| ids.map(|id| s.spawn(move || {
        let (mut worst, mut n) = ((0, String::new()), 0);
        for act in acts { for i in 0..4 { for k in 0..8 {
            let stained = belly_on_legs(id, act, i as f32 / 4.0, k as f32 * TAU / 8.0 - 0.65);
            n += (stained > 12) as i32;
            if stained > worst.0 { worst = (stained, format!("{act:?} {i} {k}")); }
        } } }
        (n > 0).then(|| format!("{id}: {n} of 384 views, worst {} half units in {}", worst.0, worst.1))
    })).into_iter().filter_map(|t| t.join().unwrap()).collect());
    assert!(bad.is_empty(), "{bad:#?}");
}

const ALL: [&str; 12] = ["som", "mek", "muek", "kuki", "pui", "pearl", "khaofang", "carrot", "koko", "salapao", "obchoei", "plathu"];
/// The picture is worked out in squares. Moved by half a square it must be the same picture, or something was left out in one of them.
#[test]
fn no_square_of_the_picture_leaves_anything_out() {
    let bad: Vec<String> = std::thread::scope(|s| ALL.map(|id| s.spawn(move || {
        let c = Character::parse(&std::fs::read_to_string(format!("{}/../characters/{id}.toml", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap();
        let (r, scale, by) = (room(&c), 1.0, 4);
        let (w, h) = (r.w.ceil() as usize + by, r.h.ceil() as usize + by);
        let (mut a, mut b, mut n, mut worst) = (vec![0; w * h], vec![0; w * h], 0, (0, String::new()));
        for act in Act::ALL { for i in 0..6 { for k in 0..8 {
            let scene = build(&c, &pose(act, act.length() * i as f32 / 6.0, c.motion.bounce), k as f32 * TAU / 8.0 + 0.3);
            render(&scene, View { scale, origin: r.origin }, &mut a, w, h);
            render(&scene, View { scale, origin: r.origin + v2(by as f32, by as f32) }, &mut b, w, h);
            let off = |(x, y): (usize, usize)| { let (p, q) = (a[y * w + x], b[(y - by) * w + x + by]); [0, 8, 16, 24].map(|s| (p >> s & 255).abs_diff(q >> s & 255)).into_iter().max().unwrap() };
            let wrong: Vec<u32> = (by..h).flat_map(|y| (0..w - by).map(move |x| (x, y))).map(off).filter(|&d| d > 6).collect();
            // A single one can be a tie between two surfaces that rounding decides.
            if wrong.len() > 1 { n += 1; let most = *wrong.iter().max().unwrap(); if most > worst.0 { worst = (most, format!("{act:?} {i} {k}")); } }
        } } }
        (n > 0).then(|| format!("{id}: {n} pictures, worst {} in {}", worst.0, worst.1))
    })).into_iter().filter_map(|t| t.join().unwrap()).collect());
    assert!(bad.is_empty(), "{bad:#?}");
}

/// Holding on, in one colour and without outline: only these limbs of the body (0 is the torso, 3 and 4 are the hind legs, 5 is the tail).
fn hanging(id: &str, t: f32, heading: f32, keep: &[usize]) -> (Vec<u32>, usize, paw_core::raster::Scene) { holding(id, Act::Hold, t, heading, keep) }
fn holding(id: &str, act: Act, t: f32, heading: f32, keep: &[usize]) -> (Vec<u32>, usize, paw_core::raster::Scene) {
    let mut c = Character::parse(&std::fs::read_to_string(format!("{}/../characters/{id}.toml", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap();
    let one = paw_core::pack::Color::hex(0x909090);
    (c.coat.base, c.coat.pattern_color, c.coat.belly, c.coat.inner_ear, c.extras.collar) = (one, one, one, one, None);
    let whole = build(&c, &pose(act, act.length() * t, 1.0), heading);
    let mut scene = whole.clone();
    scene.outline = 0.0;
    if id != "plathu" { scene.parts.truncate(1); } // otherwise the second part is its tail
    if !keep.contains(&5) { scene.parts.truncate(1); }
    let body = &mut scene.parts[0];
    (body.fuzz, body.decals, body.paints) = (None, vec![], vec![]);
    for (i, l) in body.limbs.iter_mut().enumerate() { if !keep.contains(&i) { l.cones.clear(); } }
    let (w, h) = (CANVAS_W as usize * 2, CANVAS_H as usize * 2);
    let mut px = vec![0; w * h];
    render(&scene, View { scale: 2.0, origin: ORIGIN }, &mut px, w, h);
    (px, w, whole)
}

#[test]
fn the_waist_of_nobody_is_pinched_when_it_holds_on() {
    let mut bad = vec![];
    for id in ALL { for t in [0.0, 0.25, 0.5, 0.75] { for heading in [0.0, -0.65, -1.57, 2.5, 1.57] {
        let (px, w, whole) = hanging(id, t, heading, &[0, 3, 4]);
        let row = |y: f32| ((CANVAS_H - ORIGIN.y - y) * 2.0) as usize;
        let (chest, foot) = (row(whole.parts[0].limbs[1].cones[0].a.y), row(whole.parts[0].limbs[3].cones.last().unwrap().b.y));
        let wide: Vec<f32> = (chest..foot).map(|y| px[y * w..(y + 1) * w].iter().filter(|q| **q >> 24 == 255).count() as f32 / 2.0).collect();
        // How much wider it gets again below its narrowest spot so far.
        let (mut least, mut again) = (f32::MAX, 0.0f32);
        for v in wide { least = least.min(v); again = again.max(v / least - 1.0); }
        if again > 0.21 { bad.push(format!("{id} {t} {heading}: {again:.2}")); }
    } } }
    assert!(bad.is_empty(), "{} {bad:?}", bad.len());
}

#[test]
fn no_edge_runs_around_the_root_of_a_hanging_leg() {
    let mut bad = vec![];
    for id in ALL { for t in [0.0, 0.25, 0.5, 0.75] { for heading in [-0.65, -2.5, 0.0] {
        let (px, w, whole) = hanging(id, t, heading, &[0, 3, 4]);
        // Down the middle of the nearer leg, from the hip to the foot.
        let leg = [3, 4].map(|i| &whole.parts[0].limbs[i].cones).into_iter().max_by(|a, b| a.last().unwrap().b.z.total_cmp(&b.last().unwrap().b.z)).unwrap();
        let light: Vec<i32> = leg.iter().flat_map(|k| (0..6).map(|i| k.a + (k.b - k.a) * (i as f32 / 6.0))).map(|q| (px[((CANVAS_H - ORIGIN.y - q.y) * 2.0) as usize * w + ((q.x + ORIGIN.x) * 2.0) as usize] >> 8 & 255) as i32).collect();
        // Light falls from above: a leg that is suddenly lighter again further down looks like another piece.
        let step = light.windows(6).map(|k| k[5] - k[0]).max().unwrap();
        if step > 20 { bad.push(format!("{id} {t} {heading}: {step}")); }
    } } }
    assert!(bad.is_empty(), "{} {bad:?}", bad.len());
}

#[test]
fn the_back_of_the_otter_is_one_line_down_to_its_tail_when_it_holds_on() {
    let mut bad = vec![];
    for t in [0.0, 0.25, 0.5, 0.75] { for heading in [0.0, -0.3, -0.65, TAU / 2.0, -2.5, 2.5] {
        let (px, w, whole) = hanging("plathu", t, heading, &[0, 3, 4, 5]);
        let (head, tail) = (whole.parts[0].limbs[0].cones[0].a, &whole.parts[1].limbs[0].cones);
        let tail = tail[tail.len() / 2].a;
        let row = |y: f32| ((CANVAS_H - ORIGIN.y - y) * 2.0) as usize;
        // The outline on the side of its back, row by row.
        let left = tail.x < head.x;
        let back: Vec<f32> = (row(head.y)..row(tail.y).max(row(head.y) + 60)).map(|y| { let r = &px[y * w..(y + 1) * w]; let solid = |q: &u32| q >> 24 == 255; (if left { r.iter().position(solid).unwrap_or(0) } else { w - r.iter().rposition(solid).unwrap_or(w) }) as f32 / 2.0 }).collect();
        let slope: Vec<f32> = back.windows(13).map(|k| ((k[..4].iter().sum::<f32>() - k[9..].iter().sum::<f32>()) / 4.0 / 4.5).atan().to_degrees()).collect();
        let corner = slope.windows(13).map(|k| (k[0] - k[12]).abs()).fold(0.0, f32::max);
        if corner > 26.0 { bad.push(format!("{t} {heading:.2}: {corner:.0}")); }
    } }
    assert!(bad.is_empty(), "{bad:?}");
}

/// The rows, from the top, in which this picture has anything, and how wide each is.
fn widths(px: &[u32], w: usize) -> Vec<f32> { px.chunks(w).map(|r| r.iter().filter(|q| **q >> 24 == 255).count() as f32 / 2.0).collect() }
/// The arms of a whole scene, from the shoulder to the end of the paw.
fn arm(s: &paw_core::raster::Scene, i: usize) -> f32 { let k = &s.parts[0].limbs[i].cones; (k.last().unwrap().b - k[0].a).len() }

#[test]
fn nobody_has_longer_arms_than_a_cat_when_it_holds_on() {
    let cat = arm(&hanging("som", 0.2, -0.65, &[0]).2, 1);
    let long: Vec<(&str, f32)> = ALL.into_iter().filter(|&id| !["khaofang", "mek"].contains(&id)).map(|id| (id, arm(&hanging(id, 0.2, -0.65, &[0]).2, 1) / cat)).collect(); // those have to reach out of their fur
    assert!(long.iter().all(|l| (0.8..1.2).contains(&l.1)), "{long:.2?}");
}

#[test]
fn hind_legs_are_no_thicker_than_paws_and_hang_apart_when_it_holds_on() {
    let mut bad = vec![];
    for id in ALL { for t in [0.0, 0.25, 0.5, 0.75] {
        let (px, w, whole) = hanging(id, t, -TAU / 4.0, &[0, 3, 4]);
        let feet = [3, 4].map(|i| whole.parts[0].limbs[i].cones.last().unwrap().b);
        let row = |y: f32| &px[((CANVAS_H - ORIGIN.y - y) * 2.0) as usize * w..][..w];
        // Side by side over the soles, and through the middle of each foot. A kick lifts one of them a little.
        let (low, x) = (row(feet[0].y.min(feet[1].y)), feet.map(|f| ((f.x + ORIGIN.x) * 2.0) as usize));
        let apart = (x[0].min(x[1])..x[0].max(x[1])).filter(|&x| low[x] >> 24 == 0).count() as f32 / 2.0;
        let thick = [0, 1].map(|i| { let r = row(feet[i].y); let solid = |x: &usize| r[*x] >> 24 == 255; ((x[i]..w).take_while(solid).count() + (0..x[i]).rev().take_while(solid).count()) as f32 / 2.0 });
        let paw = { let k = &whole.parts[0].limbs[1].cones; k[k.len() - 2].rb * 2.0 };
        let thick = thick[0].max(thick[1]) / paw;
        if apart < 1.0 || thick > 1.15 { bad.push(format!("{id} {t}: {apart:.1} apart, {thick:.2} times as thick")); }
    } }
    assert!(bad.is_empty(), "{} {bad:#?}", bad.len());
}

#[test]
fn hind_legs_hang_out_of_the_belly_hardly_further_than_they_stand() {
    let mut bad = vec![];
    for id in ALL.into_iter().filter(|&id| id != "khaofang") { // its feet only peep out of the fur
        // How far below the round of the body the lower foot reaches, from the side.
        let out = |act: Act| {
            let bottom = |legs: bool| {
                let mut scene = holding(id, act, 0.0, 0.0, if legs { &[0, 3, 4] } else { &[0] }).2;
                for (i, l) in scene.parts[0].limbs.iter_mut().enumerate() { if i > 4 || i > 0 && !(legs && i > 2) { l.cones.clear(); } }
                scene.parts[0].limbs.iter().flat_map(|l| &l.cones).fold(f32::MAX, |low, k| low.min(k.a.y - k.ra).min(k.b.y - k.rb))
            };
            bottom(false) - bottom(true)
        };
        let (hangs, stands) = (out(Act::Hold), out(Act::Idle));
        if hangs < 3.0 || hangs > stands * 1.2 { bad.push(format!("{id}: {hangs:.1} below the belly, standing {stands:.1}")); }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn the_belly_is_the_widest_of_the_body_when_it_holds_on() {
    let mut bad = vec![];
    for id in ALL.into_iter().filter(|id| !["mek", "pui", "khaofang", "plathu"].contains(id)) { for heading in [-0.65, -TAU / 4.0, 2.5] { // two with a ruff, a ball and a slender body
        let (px, w, whole) = hanging(id, 0.2, heading, &[0]);
        let wide = widths(&px, w);
        let row = |y: f32| wide[((CANVAS_H - ORIGIN.y - y) * 2.0) as usize];
        let trunk = &whole.parts[0].limbs[0].cones;
        let (belly, chest) = (row(trunk[0].a.y), row(trunk[1].b.y));
        if belly < chest { bad.push(format!("{id} {heading:.2}: {:.2}", belly / chest)); }
    } }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn both_front_paws_of_a_ball_of_fur_show_when_it_holds_on() {
    let mut c = Character::parse(include_str!("../../characters/khaofang.toml")).unwrap();
    let mut bad = vec![];
    for t in [0.0, 0.5] { for heading in [0.0, -0.3, -0.65, -1.1, -TAU / 4.0, -2.04, -2.5, -2.84, -TAU / 2.0] { for i in [1, 2] {
        use paw_core::pack::Color;
        (c.coat.base, c.coat.belly) = (Color::hex(0x2020C0), Color::hex(0x2020C0));
        let draw = |arms: bool| {
            let mut scene = build(&c, &pose(Act::Hold, Act::Hold.length() * t, 1.0), heading);
            scene.outline = 0.0;
            for k in &mut scene.parts[0].limbs[i].cones { (k.ca, k.cb) = (Color::hex(0xE02020), Color::hex(0xE02020)); }
            if !arms { for l in &mut scene.parts[0].limbs[1..3] { l.cones.clear(); } }
            let (w, h) = (CANVAS_W as usize * 2, CANVAS_H as usize * 2);
            let mut px = vec![0; w * h];
            render(&scene, View { scale: 2.0, origin: ORIGIN }, &mut px, w, h);
            px
        };
        let (with, without) = (draw(true), draw(false));
        let seen = with.iter().filter(|q| (*q >> 16 & 255) > 0x60 && (*q & 255) < 0x60).count() as f32 / 4.0;
        let past = with.iter().zip(&without).filter(|(a, b)| *a >> 24 == 255 && *b >> 24 == 0).count() as f32 / 4.0;
        // Towards the viewer they lie in front of the ball, otherwise they stick out of it.
        if seen < 25.0 || heading.cos().abs() > 0.7 && past < 60.0 { bad.push(format!("{t} {heading:.2} {i}: {seen:.0} square units show, {past:.0} past the fur")); }
    } } }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn no_edge_runs_around_the_shoulder_of_the_otter_when_it_holds_on() {
    let mut bad = vec![];
    for t in [0.0, 0.5] { for heading in [0.0, -0.3, -0.65, -2.5, -2.84] {
        let (px, w, whole) = hanging("plathu", t, heading, &[0, 1, 2]);
        let arm = [1, 2].map(|i| &whole.parts[0].limbs[i].cones).into_iter().max_by(|a, b| a.last().unwrap().b.z.total_cmp(&b.last().unwrap().b.z)).unwrap();
        // From well inside the body along the nearer arm to its middle.
        let (from, to) = (arm[0].a - (arm[2].a - arm[0].a) * 0.6, arm[2].b);
        let light: Vec<i32> = (0..40).map(|i| from + (to - from) * (i as f32 / 39.0)).map(|q| (px[((CANVAS_H - ORIGIN.y - q.y) * 2.0) as usize * w + ((q.x + ORIGIN.x) * 2.0) as usize] >> 8 & 255) as i32).collect();
        let step = light.windows(5).map(|k| (k[4] - k[0]).abs()).max().unwrap();
        if step > 12 { bad.push(format!("{t} {heading:.2}: {step}")); }
    } }
    assert!(bad.is_empty(), "{bad:?}");
}

/// The light along a line through a picture of one colour, and how deep the deepest dark band in it is: darker than something on both sides.
/// Such bands are what makes a body look strung together from pieces, however softly they fade.
fn light_along(px: &[u32], w: usize, line: &[V2]) -> Vec<i32> {
    line.windows(2).flat_map(|k| (0..24).map(move |i| k[0] + (k[1] - k[0]) * (i as f32 / 24.0))).filter_map(|q| {
        let q = px[((CANVAS_H - ORIGIN.y - q.y) * 2.0) as usize * w + ((q.x + ORIGIN.x) * 2.0) as usize];
        (q >> 24 == 255).then_some((q >> 8 & 255) as i32)
    }).collect()
}
fn dark_band(light: &[i32]) -> i32 {
    (0..light.len()).map(|i| light[..=i].iter().max().unwrap().min(light[i..].iter().max().unwrap()) - light[i]).max().unwrap_or(0)
}

#[test]
fn no_dark_bands_run_across_anybody_that_holds_on() {
    let mut bad = vec![];
    for id in ALL { for t in [0.0, 0.5] { for heading in [0.0, -0.65, -TAU / 4.0, -2.5, 2.5] {
        let at = |q: paw_core::math::V3| v2(q.x, q.y);
        // Down the body into each hind leg, and across it into each front leg.
        let (px, w, whole) = hanging(id, t, heading, &[0, 3, 4]);
        let limbs = &whole.parts[0].limbs;
        let shoulders = (at(limbs[1].cones[0].a) + at(limbs[2].cones[0].a)) * 0.5;
        for i in [3, 4] {
            let k = &limbs[i].cones;
            let band = dark_band(&light_along(&px, w, &[shoulders, at(k[0].a), at(k[2].a), at(k.last().unwrap().b)]));
            println!("BAND {id} {t} {heading:.2} leg {i}: {band}");
            if band > 12 { bad.push(format!("{id} {t} {heading:.2} leg {i}: {band}")); }
        }
    } } }
    assert!(bad.is_empty(), "{} {bad:#?}", bad.len());
}

#[test]
fn the_front_legs_of_a_ball_of_fur_grow_out_of_its_ruff() {
    let c = Character::parse(include_str!("../../characters/khaofang.toml")).unwrap();
    let mut bad = vec![];
    for act in [Act::Hold, Act::Dizzy] { for heading in [-0.65, -2.5, -1.2, -1.9] { for t in [0.3, 0.6] {
        let mut scene = build(&c, &pose(act, act.length() * t, 1.0), heading);
        scene.outline = 0.0;
        for p in &mut scene.parts { p.decals.clear(); }
        let (w, h) = (CANVAS_W as usize * 2, CANVAS_H as usize * 2);
        let draw = |s: &paw_core::raster::Scene| { let mut px = vec![0; w * h]; render(s, View { scale: 2.0, origin: ORIGIN }, &mut px, w, h); px };
        let with = draw(&scene);
        // The nearer leg, against the fur that is behind it.
        let near = [1, 2].into_iter().max_by(|&a, &b| { let z = |i: usize| scene.parts[0].limbs[i].cones.last().unwrap().b.z; z(a).total_cmp(&z(b)) }).unwrap();
        let leg = scene.parts[0].limbs[near].cones.clone();
        for i in [1, 2] { scene.parts[0].limbs[i].cones.clear(); }
        let without = draw(&scene);
        let color = |px: &[u32], q: paw_core::math::V3| { let q = px[((CANVAS_H - ORIGIN.y - q.y) * 2.0) as usize * w + ((q.x + ORIGIN.x) * 2.0) as usize]; [16, 8, 0].map(|b| (q >> b & 255) as i32) };
        let hidden = |q: paw_core::math::V3| without[((CANVAS_H - ORIGIN.y - q.y) * 2.0) as usize * w + ((q.x + ORIGIN.x) * 2.0) as usize] >> 24 < 255;
        let apart = |q| { let (a, b) = (color(&with, q), color(&without, q)); if hidden(q) { 0 } else { (0..3).map(|i| (a[i] - b[i]).abs()).sum::<i32>() } }; // past the outline there is no fur
        // Where it first comes out of that fur, it looks like it.
        let (all, end) = ([1, 2, 3, 4, 5].map(|k| apart(leg[k].a)), color(&with, leg.last().unwrap().b));
        let root = all.into_iter().find(|d| *d > 0).unwrap_or(0);
        // The paw keeps the colour of the leg, but for the shade on it: the ruff has twice as much blue in it.
        if root > 40 || end[2] as f32 / end[0] as f32 > 0.39 { bad.push(format!("{act:?} {heading} {t}: {root:?} from the fur, paw {end:?}")); }
    } } }
    assert!(bad.is_empty(), "{} {bad:#?}", bad.len());
}

/// From the fur towards the toes the colour goes over slowly: nowhere a step, however the leg points.
#[test]
fn the_colour_of_a_ruff_fades_out_along_the_paws_that_reach_out_of_it() {
    let c = Character::parse(include_str!("../../characters/khaofang.toml")).unwrap();
    let mut bad = vec![];
    for act in [Act::Hold, Act::Dizzy] { for heading in [-1.57, -1.2, -0.9, -0.65, -2.2, -2.5] {
        let mut scene = build(&c, &pose(act, act.length() * 0.45, 1.0), heading);
        scene.outline = 0.0;
        for p in &mut scene.parts { p.decals.clear(); }
        let (w, h) = (CANVAS_W as usize * 4, CANVAS_H as usize * 4);
        let mut px = vec![0; w * h];
        render(&scene, View { scale: 4.0, origin: ORIGIN }, &mut px, w, h);
        let near = [1, 2].into_iter().max_by(|&a, &b| { let z = |i: usize| scene.parts[0].limbs[i].cones.last().unwrap().b.z; z(a).total_cmp(&z(b)) }).unwrap();
        let leg = &scene.parts[0].limbs[near].cones;
        let (root, paw) = (v2(leg[0].a.x, leg[0].a.y), v2(leg.last().unwrap().b.x, leg.last().unwrap().b.y));
        let from = if (root - paw).len() > 5.0 { (root - paw) * (1.0 / (root - paw).len()) } else { v2(0.0, 1.0) };
        // How much blue there is for the red: that of the ruff, the leg and what lies between, whatever the light.
        // Pointed locks of fur lie over it, so it is the whole width of the leg that counts.
        let across = v2(-from.y, from.x);
        let pale: Vec<f32> = (-12..=48).filter_map(|i| {
            let row: Vec<f32> = (-6..=6).map(|j| paw + from * (i as f32 * 0.25) + across * (j as f32 * 0.5)).map(|q| px[((CANVAS_H - ORIGIN.y - q.y) * 4.0) as usize * w + ((q.x + ORIGIN.x) * 4.0) as usize]).filter(|q| q >> 24 == 255).map(|q| (q & 255) as f32 / (q >> 16 & 255) as f32).collect();
            (row.len() == 13).then(|| row.iter().sum::<f32>() / 13.0)
        }).collect();
        let step = pale.windows(5).map(|k| (k[4] - k[0]).abs()).fold(0.0, f32::max); // within one unit
        if step > 0.085 || pale[0] > 0.36 { bad.push(format!("{act:?} {heading}: {step:.3} within one unit, toes {:.2}", pale[0])); }
    } }
    assert!(bad.is_empty(), "{} {bad:#?}", bad.len());
}

//! The animals in the window: small ones on the shelf, a picture of every move, and the large one that is alive.
use paw_core::math::{lerp, mix, smooth, v2, v3, V2};
use paw_core::motion::{pose, Act, Pose};
use paw_core::pack::Character;
use paw_core::raster::{render, Scene, View};
use paw_core::rig::{build, clasp, spot, toes, DOWN_COS, DOWN_SIN};
use paw_ui::control::{rect, Rect};
use paw_ui::paint::Sprite;
use std::f32::consts::FRAC_PI_2;

/// The lower left and the upper right corner of what a scene shows, in units from the spot on the ground. Without `shadows` that of the animal alone.
fn extent(s: &Scene, shadows: bool) -> (V2, V2) {
    let (mut lo, mut hi) = (v2(f32::MAX, f32::MAX), v2(f32::MIN, f32::MIN));
    let mut add = |x: f32, y: f32, rx: f32, ry: f32| { lo = v2(lo.x.min(x - rx), lo.y.min(y - ry)); hi = v2(hi.x.max(x + rx), hi.y.max(y + ry)); };
    for c in s.parts.iter().flat_map(|p| &p.limbs).flat_map(|l| &l.cones) { for (p, r) in [(c.a, c.ra), (c.b, c.rb)] { if r > 0.5 { add(p.x, p.y, r + s.outline, r + s.outline); } } }
    if shadows { for q in &s.shadows { add(q.at.x, q.at.y, q.rx, q.ry); } }
    (lo, hi)
}

/// `scale`: pixels per unit.
fn shoot(s: &Scene, scale: f32) -> Sprite {
    let (lo, hi) = extent(s, true);
    let origin = v2(-lo.x, -lo.y) + v2(2.0, 2.0) * (1.0 / scale);
    let (w, h) = (((hi.x - lo.x) * scale).ceil() as usize + 4, ((hi.y - lo.y) * scale).ceil() as usize + 4);
    let mut px = vec![0; w * h];
    // The foot on a whole pixel, so that it does not tremble from one picture to the next.
    let (x, y) = ((origin.x * scale).round(), (origin.y * scale).round());
    render(s, View { scale, origin: v2(x / scale, y / scale) }, &mut px, w, h);
    Sprite { px, w, h, foot: (x as i32, h as i32 - y as i32) }
}

/// One on the shelf, facing the viewer. `left` and `wide` are those of the animal without its shadow, in points, `left` seen from its foot. `low`: how far below the line it stands on the foot is.
pub struct Small { pub sprite: Sprite, pub left: f32, pub wide: f32, pub low: f32 }
pub fn small(c: &Character, zoom: f32) -> Small {
    let scene = build(c, &pose(Act::Idle, Act::Idle.length() * 0.1, c.motion.bounce), -FRAC_PI_2);
    let (lo, hi) = extent(&scene, false);
    let s = (78.0 / hi.y).min(67.0 / (hi.x - lo.x));
    let sprite = shoot(&scene, s * zoom);
    // What is really to be seen is measured in the picture, because long fur ends before its balls do.
    let on = |x: &usize| (0..sprite.h).any(|y| sprite.px[y * sprite.w + x] >> 24 > 200);
    let (a, b) = ((0..sprite.w).find(on).unwrap_or(0), (0..sprite.w).rev().find(on).map_or(sprite.w, |x| x + 1));
    Small { left: (a as i32 - sprite.foot.0) as f32 / zoom, wide: (b - a) as f32 / zoom, low: ((sprite.h as i32 - sprite.foot.1) as f32 / zoom - 7.0).max(0.0), sprite }
}

/// The little one beside the name of the program.
pub fn face(c: &Character, zoom: f32) -> Sprite { shoot(&build(c, &pose(Act::Idle, Act::Idle.length() * 0.1, c.motion.bounce), -FRAC_PI_2), 0.3 * zoom) }
/// Asleep on the plank of the page with the settings. Its foot is its lowest point.
pub fn sleeper(c: &Character, zoom: f32) -> Sprite {
    let scene = build(c, &pose(Act::Sleep, Act::Sleep.length() * 0.25, c.motion.bounce), -1.0);
    let (lo, hi) = extent(&scene, true);
    let mut s = shoot(&scene, (150.0 / (hi.y - lo.y)).min(190.0 / (hi.x - lo.x)).min(1.8) * zoom);
    s.foot.1 = s.h as i32;
    s
}

/// A move: what it is, and how it is shown on its card. `tall`, `wide`, `aside`: the room for the animal there. On the stage it turns to `faces` and goes on for `secs`.
pub struct Move { pub act: Act, part: f32, heading: f32, tall: f32, wide: f32, aside: f32, faces: f32, secs: f32 }
#[allow(clippy::too_many_arguments)]
const fn a(act: Act, part: f32, heading: f32, tall: f32, wide: f32, aside: f32, faces: f32, secs: f32) -> Move { Move { act, part, heading, tall, wide, aside, faces, secs } }
pub const MOVES: [Move; 8] = [
    a(Act::Walk, 0.5, -0.38, 52.0, 72.0, 5.0, -0.5, 4.3), a(Act::Run, 0.833, -0.25, 48.0, 62.0, 9.0, -0.4, 3.8), a(Act::TapLeft, 0.4, -1.25, 52.0, 62.0, -11.0, -0.8, 3.0), a(Act::Hold, 0.3, -0.65, 52.0, 70.0, 4.0, -0.65, 4.4),
    a(Act::Roll, 0.77, -0.8, 54.0, 62.0, -4.0, -0.8, 2.4), a(Act::Purr, 0.2, -1.2, 50.0, 58.0, 0.0, -1.0, 4.8), a(Act::Dizzy, 0.1, -1.2, 49.0, 64.0, 0.0, -1.2, 2.8), a(Act::Sleep, 0.25, -1.0, 46.0, 62.0, -6.0, -1.0, 6.0),
];
/// The picture on a card is this large, and is measured in these points.
pub const CARD: (f32, f32) = (96.0, 60.0);
/// `x`, `y`, `w`, `h`: the animal in the picture. `tip`: where the pointer is that it hangs on.
pub struct Card { pub sprite: Sprite, pub at: Rect, pub foot: (f32, f32), pub tip: (f32, f32) }

/// Hanging, it swings to the side.
fn swung(mut p: Pose, heading: f32, by: f32) -> Pose { (p.tip, p.lean) = (-by * heading.cos(), by * heading.sin()); p }
/// Where the pointer is that it holds on to, in units from the spot on the ground, y up.
fn grip(c: &Character, p: &Pose, heading: f32) -> V2 {
    let (m, toes) = (mix(p.paws[0], p.paws[1], 0.5), toes(c, p.aloft));
    let q = spot(p, heading, v3(m.x * lerp(c.body.length, clasp(c), p.aloft) + toes.x, m.y * toes.y, m.z + toes.z));
    v2(q.x, q.z * DOWN_COS + q.y * DOWN_SIN)
}

/// `scale`: pixels per point of the card.
pub fn card(c: &Character, k: usize, scale: f32) -> Card {
    let m = &MOVES[k];
    let mut p = pose(m.act, m.act.length() * m.part, c.motion.bounce);
    if m.act == Act::Hold { p = swung(p, m.heading, -0.3); }
    let scene = build(c, &p, m.heading);
    let (lo, hi) = extent(&scene, true);
    let (w, h) = (hi.x - lo.x, hi.y - lo.y);
    let s = (m.tall / h).min(m.wide / w);
    let x = CARD.0 / 2.0 - w * s / 2.0 + m.aside;
    let y = if matches!(m.act, Act::Dizzy | Act::Sleep) { CARD.1 - h * s - 1.0 } else { 5.0 + (m.tall - h * s) / 2.0 };
    let (foot, g) = ((x - lo.x * s, y + hi.y * s), grip(c, &p, m.heading));
    Card { sprite: shoot(&scene, s * scale), at: rect(x, y, w * s, h * s), foot, tip: (foot.0 + g.x * s, foot.1 - g.y * s) }
}

/// What the large one does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Play { Rest, Move(usize), Nap,
    /// Shows how fast it follows.
    Stroll }

/// The large animal. Its foot stands at `foot`, in points.
pub struct Stage { c: Character, zoom: f32, scale: f32, pub foot: (f32, f32), pub play: Play, t: f32, since: f32, from: Pose, shown: Pose, act: Act, heading: f32, pub sprite: Sprite, 
    /// Where it stands now, and where it stood before this move.
    at: (f32, f32), left: (f32, f32), stands: (f32, f32),
    /// Where the pointer is that it can hang on.
    hook: (f32, f32) }
/// Where its lowest point stands, and the middle of the rug.
const FLOOR: f32 = 388.0;
const MIDDLE: f32 = 492.0;

impl Stage {
    pub fn new(c: Character, zoom: f32) -> Stage {
        let p = pose(Act::Idle, 0.43, c.motion.bounce);
        let (lo, hi) = extent(&build(&c, &p, MOVES[2].faces), true);
        // Points per unit: as large as it goes with the ears inside of the arch.
        let scale = (284.0 / (hi.y - lo.y)).min(300.0 / (hi.x - lo.x)).min(3.0);
        let foot = (MIDDLE - (lo.x + hi.x) / 2.0 * scale * 0.5, FLOOR - (-lo.y * scale - 14.0).max(0.0));
        // Hanging, it is in the middle between the top of the stage and its name.
        let held = pose(Act::Hold, 1.0, c.motion.bounce);
        let ((low, high), g) = (extent(&build(&c, &held, MOVES[3].faces), false), grip(&c, &held, MOVES[3].faces));
        let hook = (MIDDLE + (g.x - (low.x + high.x) / 2.0) * scale, 238.0 + ((low.y + high.y) / 2.0 - g.y) * scale);
        let mut s = Stage { c, zoom, scale, foot, play: Play::Rest, t: 0.43, since: 9.0, from: p, shown: p, act: Act::Idle, heading: MOVES[2].faces, sprite: Sprite::default(), at: foot, left: foot, stands: foot, hook };
        s.draw();
        s
    }
    pub fn play(&mut self, play: Play) { if play != self.play { self.play = play; self.since = 0.0; } else { self.since = self.since.min(0.2); } }

    /// Whether the next picture would be another one.
    pub fn moves(&self) -> bool { !(self.act == Act::Sleep && self.since > 0.6) }
    /// Seconds until that.
    pub fn rhythm(&self) -> f64 { if self.act == Act::Idle && self.since > 0.4 { 1.0 / 20.0 } else { 1.0 / 38.0 } }

    /// `eager`: how many times as fast as usual it strolls. Gives back whether a move has come to its end.
    pub fn tick(&mut self, dt: f32, eager: f32) -> bool {
        let over = matches!(self.play, Play::Move(k) if self.since >= MOVES[k].secs);
        if over { self.play = Play::Rest; self.since = 0.0; }
        let (act, faces, rate) = match self.play { Play::Rest => (Act::Idle, MOVES[2].faces, 1.0), Play::Nap => (Act::Sleep, MOVES[7].faces, 1.0), Play::Stroll => (if eager > 1.35 { Act::Run } else { Act::Walk }, MOVES[0].faces, eager), Play::Move(k) => (MOVES[k].act, MOVES[k].faces, 1.0) };
        if act != self.act { (self.act, self.from, self.t, self.since) = (act, self.shown, 0.0, if self.play == Play::Stroll { 0.0 } else { self.since }); self.left = self.at; }
        self.t += dt * rate;
        self.since += dt;
        self.heading += (faces - self.heading) * (1.0 - (-dt * 12.0).exp());
        // One tap a second, and one tumble after the other.
        let t = match act { Act::TapLeft => self.t % 1.0, Act::Roll => self.t % act.length(), _ => self.t };
        let mut p = pose(act, t, self.c.motion.bounce);
        if act == Act::Hold { p = swung(p, self.heading, 0.28 * (self.t * 2.9).sin()); }
        let part = smooth(0.0, 0.2, self.since);
        self.shown = self.from.blend(&p, part);
        // It hangs on a pointer that stays where it is, so the animal is put where its paws reach it.
        let to = if act == Act::Hold { let g = grip(&self.c, &self.shown, self.heading); (self.hook.0 - g.x * self.scale, self.hook.1 + g.y * self.scale) } else { self.foot };
        self.at = (lerp(self.left.0, to.0, part), lerp(self.left.1, to.1, part));
        self.draw();
        over
    }
    fn draw(&mut self) {
        let scene = build(&self.c, &self.shown, self.heading);
        // In the middle of a tumble it is lower than its feet are, and a long tail reaches far. Neither may cover what is around it.
        let (lo, hi) = extent(&scene, false);
        self.stands = (self.at.0.min(734.0 - hi.x * self.scale).max(266.0 - lo.x * self.scale), self.at.1.min(416.0 + lo.y * self.scale));
        self.sprite = shoot(&scene, self.scale * self.zoom);
    }

    pub fn stands(&self) -> (f32, f32) { self.stands }
    pub fn pointer(&self) -> Option<(f32, f32)> { (self.act == Act::Hold).then_some(self.hook) }
    /// What the last picture covers, in points.
    pub fn area(&self) -> Rect {
        let (x, y) = self.stands();
        rect(x - self.sprite.foot.0 as f32 / self.zoom, y - self.sprite.foot.1 as f32 / self.zoom, self.sprite.w as f32 / self.zoom, self.sprite.h as f32 / self.zoom).grow(1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use paw_core::shelf::{list, take};
    fn all() -> Vec<Character> { list(None).iter().map(|i| take(i).unwrap()).chain((1..=12).map(|n| Character::parse(&paw_core::random::character(n)).unwrap())).collect() }
    fn whole(s: &Sprite) -> bool { (0..s.w).all(|x| s.px[x] >> 24 == 0 && s.px[(s.h - 1) * s.w + x] >> 24 == 0) && (0..s.h).all(|y| s.px[y * s.w] >> 24 == 0 && s.px[y * s.w + s.w - 1] >> 24 == 0) }

    #[test]
    fn nobody_is_cut_off_and_everybody_fits_the_shelf() {
        for c in all() { for z in [1.0, 1.5] {
            let s = small(&c, z);
            assert!(whole(&s.sprite), "{} is cut off", c.id);
            assert!((40.0..71.0).contains(&s.wide) && s.sprite.foot.1 as f32 / z < 84.0, "{}: {} wide, {} high", c.id, s.wide, s.sprite.foot.1 as f32 / z);
        } }
    }
    #[test]
    fn every_card_holds_its_animal() {
        for c in all() { for k in 0..MOVES.len() {
            let d = card(&c, k, 1.149);
            assert!(whole(&d.sprite), "{} {k}", c.id);
            assert!(d.at.x > -1.0 && d.at.right() < CARD.0 + 1.0 && d.at.y > -1.0 && d.at.bottom() < CARD.1 + 1.5, "{} {k}: {:?}", c.id, d.at);
        } }
    }
    #[test]
    fn the_large_one_stays_on_the_stage_in_every_move() {
        std::thread::scope(|all_of_them| for c in all() { all_of_them.spawn(move || {
            let id = c.id.clone();
            let mut s = Stage::new(c, 0.5);
            for k in 0..MOVES.len() {
                s.play(Play::Move(k));
                let mut n = 0;
                while !s.tick(0.05, 1.0) {
                    n += 1;
                    assert!(n < 200, "{k} never ends");
                    // The animal itself: its soft shadow may go further.
                    let (q, (x, y)) = (&s.sprite, s.stands());
                    let solid = |x: usize, y: usize| q.px[y * q.w + x] >> 24 > 200;
                    let low = (0..q.h).rev().find(|&y| (0..q.w).any(|x| solid(x, y))).unwrap();
                    let (left, right) = ((0..q.w).find(|&x| (0..q.h).any(|y| solid(x, y))).unwrap(), (0..q.w).rev().find(|&x| (0..q.h).any(|y| solid(x, y))).unwrap());
                    let (left, right, low) = (x + (left as i32 - q.foot.0) as f32 * 2.0, x + (right as i32 + 1 - q.foot.0) as f32 * 2.0, y + (low as i32 + 1 - q.foot.1) as f32 * 2.0);
                    assert!(left >= 256.0 && right <= 744.0 && s.area().y >= 52.0 && low <= 420.0, "{id} {k} at {n}: {left} {right} {low}");
                }
                assert_eq!(s.play, Play::Rest);
            }
        }); });
    }
    #[test]
    fn asleep_it_needs_no_more_pictures() {
        let mut s = Stage::new(all().remove(0), 0.5);
        s.play(Play::Nap);
        for _ in 0..20 { s.tick(0.05, 1.0); }
        assert!(!s.moves());
        s.play(Play::Rest);
        s.tick(0.05, 1.0);
        assert!(s.moves());
    }
}

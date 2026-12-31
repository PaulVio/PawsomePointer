//! Decides what the animal does, from the pointer, the clicks and the time. Knows nothing of Windows.
use crate::math::*;
use crate::motion::{gait_stride, pose, Act, Pose};
use crate::pack::Character;
use crate::rig::{clasp, spot, toes, DOWN_COS, DOWN_SIN};
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button { Left, Right, Middle }
impl Button {
    /// The paws it is answered with: 0 is the left front one, 1 the right.
    fn uses(self, leg: usize) -> bool { match self { Button::Left => leg == 0, Button::Right => leg == 1, Button::Middle => leg < 2 } }
}

/// What to show now. `at` is the spot on the ground under the cat, in screen pixels (y down).
/// `wait` is how many seconds this picture stays right: 0 while moving, infinite when asleep.
#[derive(Clone, Copy, Debug)]
pub struct Frame { pub at: V2, pub pose: Pose, pub heading: f32, pub act: Act, pub wait: f32 }

// Lengths are in units of the skeleton, speeds in units per second.
/// At rest it looks this far away from the viewer, to the side where the pointer is.
const FACING: f32 = 0.65;
/// Where the pointer is then, seen from the spot under the cat: in front of the paws, so that a tap lands on it.
const SEAT: V2 = v2(27.0, 5.5);
/// Room it needs above the ground and to each side. Under the top of the screen it stands lower, and then further
/// to the side, or its head would cover the pointer.
const TALL: f32 = 92.0;
const WIDE: f32 = 47.0;
const ASIDE: f32 = 34.0;
const HEAD: f32 = 41.0;
/// It sets off when the pointer is this far from there. Anything nearer the paw reaches by itself.
const SLACK: V2 = v2(13.0, 8.0);
/// Speed per unit still to go, the speed it arrives with, and how fast the speed itself follows.
const PULL: f32 = 6.0;
const ARRIVE: f32 = 10.0;
const EAGER: f32 = 24.0;
const TOP: f32 = 6000.0;
/// So near the goal it turns to the viewer and steps the rest of the way sideways, if need be.
/// Once it faces the viewer, it takes this much more before it turns away again.
const NEAR: f32 = 30.0;
const NEAR_FACING: f32 = 75.0;
/// Ground speed of those side steps.
const SIDLE: f32 = 190.0;
/// Speed at which it breaks into a run, and at which it falls back to a walk, as it looks to someone moving the mouse:
/// a drag up the screen counts for a little more than one sideways, not for double as the ground under it does.
const RUN_FROM: f32 = 200.0;
const WALK_FROM: f32 = 150.0;
const CLIMB: f32 = 1.6;
/// Walking fast, the legs move at most this much quicker than usual, and reach further instead.
const QUICK_STEP: f32 = 2.2;
const LONG_STEP: f32 = 1.75;
/// Seconds without anything to do before it sits, and before it stretches and goes to sleep.
const SIT: f32 = 2.5;
const TIRED: f32 = 25.0;
/// How long one side step takes, and how far a paw may be from its place before it takes one.
const STEP: f32 = 0.11;
const LOOSE: f32 = 3.0;
/// When a tapping paw is up, down on the spot, and lifted off again.
const TAP_UP: f32 = 0.05;
const TAP_DOWN: f32 = 0.12;
const TAP_OFF: f32 = 0.24;
/// How long a click waits for the cat to come within reach.
const PATIENCE: f32 = 1.2;

/// A drag this long with the button down is worth clinging to. It jumps at the pointer from this near, or from
/// further off the faster it goes, and the jump takes this long.
const GRIP: f32 = 8.0;
const CATCH: f32 = 95.0;
const JUMP: f32 = 0.2;
/// The wheel counts as turning for this long after its last notch.
const SPUN: f32 = 0.25;
/// Shaking is this many turns within so many seconds, each after a way of at least this length. Faster than HARD, it gets dizzy.
const TURNS: usize = 4;
const BRISK: f32 = 0.75;
const SWING: f32 = 45.0;
const HARD: f32 = 2400.0;
/// It keeps purring for this long after the last stroke, if the pointer stays about this near.
const GLOW: f32 = 1.5;
const TOUCH: f32 = 260.0;

/// Notices when the pointer goes to and fro. `axis` is the one along which it has to turn back.
#[derive(Clone, Copy)]
struct Shake { axis: V2, base: V2, far: V2, last: V2, path: f32, turns: [(f64, f32); TURNS] }
impl Shake {
    fn both(p: V2) -> [Shake; 2] { [v2(1.0, 0.0), v2(0.0, 1.0)].map(|axis| Shake { axis, base: p, far: p, last: p, path: 0.0, turns: [(-9.0, 0.0); TURNS] }) }
    /// The pointer is at `p` (in units) at time `now`. Returns how fast it is being shaken, whenever it turns back.
    fn at(&mut self, now: f64, p: V2) -> Option<f32> {
        self.path += (p - self.last).len();
        self.last = p;
        let beyond = (p - self.far).dot(self.axis);
        if beyond * (self.far - self.base).dot(self.axis) >= 0.0 { self.far = p; return None; }
        if beyond.abs() < SWING * 0.5 { return None; }
        let (swing, back) = ((self.far - self.base).len(), (p - self.far).len());
        // Round and round is not to and fro.
        let straight = self.path - back < swing * 1.3;
        (self.base, self.far, self.path) = (self.far, p, back);
        if swing < SWING || !straight { return None; }
        self.turns.rotate_left(1);
        self.turns[TURNS - 1] = (now, swing);
        let time = (now - self.turns[0].0) as f32;
        (time < BRISK).then(|| self.turns[1..].iter().map(|t| t.1).sum::<f32>() / time)
    }
}

/// A paw on the ground, or on its way (`t` below 1) from `from` to its place. In units on the ground, not turning with the cat.
#[derive(Clone, Copy, Default)]
struct Foot { at: V3, from: V3, t: f32 }

pub struct Brain {
    at: V2, vel: V2, heading: f32, spin: f32, side: f32, lead: f32,
    scale: f32, bounce: f32, body: V2, clasp: f32,
    /// The toes of a front leg, on the ground and while it hangs.
    toes: [V3; 2],
    /// The upper left and lower right corner of the screen the pointer is on, if known.
    pub screen: Option<(V2, V2)>,
    /// How eagerly it follows, 1 being normal.
    pub eager: f32,
    act: Act, t: f32,
    /// The pose the current move started from, and how long ago that was.
    from: Pose, faded: f32, shown: Pose,
    moving: bool, running: bool,
    /// Near the goal: facing the viewer, stepping sideways.
    near: bool,
    /// Whether the paws are placed one by one instead of by the gait.
    placing: bool, feet: [Foot; 4],
    /// A click that has not been answered yet and its age; the spot being tapped, by which leg.
    asked: Option<(Button, f32)>, spot: Option<(V2, Button)>,
    /// Where the pointer last came to rest, and for how long nothing has happened.
    pointer: V2, rest: f32,
    /// Where the pointer was on the last tick, and its speed.
    last: V2, hand: V2,
    /// Whether the left button is down, where it went down, and whether something is being dragged with it.
    held: bool, grip: Option<V2>, dragging: bool,
    /// Clinging: where it jumped from, seen from the pointer, and how far it swings to the side, and how fast.
    leap: V2, swing: f32, swinging: f32,
    /// The last notch of the wheel and its age; the way the current roll goes.
    wheel: (bool, f32), forward: bool,
    /// Time so far, both axes of the shaking, and how long ago it was stroked.
    /// In seconds. It grows for weeks, which is too much for an `f32`.
    clock: f64, shake: [Shake; 2], stroked: f32,
}

impl Brain {
    /// `at` is where it stands, `scale` is pixels per unit, `c` tells how long its body is and how springy it moves.
    pub fn new(at: V2, scale: f32, c: &Character) -> Brain {
        let p = pose(Act::Idle, 0.0, c.motion.bounce);
        Brain { at, vel: v2(0.0, 0.0), heading: TAU - FACING, spin: 0.0, side: 1.0, lead: 0.0, scale, bounce: c.motion.bounce, body: v2(c.body.length, c.body.girth), clasp: clasp(c), toes: [toes(c, 0.0), toes(c, 1.0)], screen: None, eager: 1.0,
            act: Act::Idle, t: 0.0, from: p, faded: 1.0, shown: p, moving: false, running: false, near: true, placing: false, feet: [Foot::default(); 4],
            asked: None, spot: None, pointer: at, rest: 0.0, last: at, hand: v2(0.0, 0.0),
            held: false, grip: None, dragging: false, leap: v2(0.0, 0.0), swing: 0.0, swinging: 0.0, wheel: (false, 9.0), forward: false,
            clock: 0.0, shake: Shake::both(at * (1.0 / scale)), stroked: 9.0 }
    }

    pub fn click(&mut self, b: Button) { (self.asked, self.rest) = (Some((b, 0.0)), 0.0); }

    /// Whether the left button is down now.
    pub fn press(&mut self, down: bool) { (self.held, self.grip, self.dragging) = (down, None, false); }
    /// The wheel has turned, forward meaning up.
    pub fn scroll(&mut self, forward: bool) { (self.wheel, self.rest) = ((forward, 0.0), 0.0); }
    /// The screen it is on now wants another size.
    pub fn set_scale(&mut self, scale: f32) {
        let old = self.centre();
        self.scale = scale;
        let shift = self.centre() - old;
        for f in &mut self.feet { (f.at, f.from) = (f.at + shift, f.from + shift); }
        self.shake = Shake::both(self.last * (1.0 / scale));
    }

    fn start(&mut self, act: Act) {
        let gait = |a| matches!(a, Act::Walk | Act::Run);
        // From walk to run the legs carry on where they were.
        self.t = if gait(act) && gait(self.act) { self.t / self.act.length() * act.length() } else { 0.0 };
        self.shown.tip = (self.shown.tip + PI).rem_euclid(TAU) - PI; // once round is not at all
        (self.act, self.from, self.faded) = (act, self.shown, 0.0);
    }

    fn during(&self, act: Act) -> bool { self.act == act && self.t < act.length() }
    fn tapping(&self) -> bool { [Act::TapLeft, Act::TapRight, Act::TapBoth].iter().any(|&a| self.during(a)) }

    /// The way to the seat on one side of the pointer, in units on the screen (y down).
    /// `side` is 1 when it stands to the left of the pointer and -1 when it stands to the right.
    fn way(&self, pointer: V2, side: f32) -> V2 {
        let low = self.lowered(pointer);
        let aside = SEAT.x + ASIDE * smooth(6.0, 24.0, low);
        // In a corner the head would stick out behind the pointer, so it keeps a little further away.
        let edge = self.screen.map_or(f32::MAX, |(a, b)| if side < 0.0 { pointer.x - a.x } else { b.x - pointer.x }) / self.scale;
        (pointer - self.at) * (1.0 / self.scale) - v2(aside.max(HEAD - edge) * side, SEAT.y - low)
    }

    /// How much lower than usual it has to stand to fit under the top of the screen.
    fn lowered(&self, pointer: V2) -> f32 { self.screen.map_or(0.0, |(a, _)| (TALL + SEAT.y - (pointer.y - a.y) / self.scale).max(0.0)) }

    /// The only side with room for it, when the pointer is near the left or right end of the screen.
    fn forced(&self, pointer: V2) -> Option<f32> {
        let (a, b) = self.screen?;
        let need = (SEAT.x + ASIDE * smooth(6.0, 24.0, self.lowered(pointer)) + WIDE) * self.scale;
        if pointer.x - a.x < need { Some(-1.0) } else if b.x - pointer.x < need { Some(1.0) } else { None }
    }

    /// Speed over the ground: the camera looks down, so a step up the screen covers more ground than one sideways.
    fn ground(&self) -> V2 { v2(self.vel.x, -self.vel.y / DOWN_SIN) }

    /// From the cat's own forward and left to the ground of the screen, and back.
    fn centre(&self) -> V3 { v3(self.at.x / self.scale, -self.at.y / self.scale / DOWN_SIN, 0.0) }
    /// How much further forward than in the pose leg `i` stands on this body, or holds on while it hangs.
    fn long(&self, i: usize, aloft: f32) -> f32 { if i < 2 { lerp(self.body.x, self.clasp, aloft) } else { self.body.x } }
    fn toes(&self, aloft: f32) -> V3 { mix(self.toes[0], self.toes[1], aloft) }
    fn to_ground(&self, p: V3, i: usize, aloft: f32) -> V3 { v3(p.x * self.long(i, aloft), p.y * self.body.y, p.z).yaw(self.heading) + self.centre() }
    fn to_own(&self, p: V3, i: usize, aloft: f32) -> V3 {
        let q = (p - self.centre()).yaw(-self.heading);
        v3(q.x / self.long(i, aloft), q.y / self.body.y, q.z)
    }

    /// Where a front paw has to be for its end to show right on `spot`, or as near as a leg gets, and whether that is on it.
    /// `p` is the pose of the body.
    fn reach(&self, spot: V2, p: &Pose) -> (V3, bool) {
        let (wide, tall) = (1.0 + p.squash * 0.5, 1.0 - p.squash);
        let (x, up) = ((spot.x - self.at.x) / self.scale, (self.at.y - spot.y) / self.scale);
        // Many places in the room show at the same spot. Down to the seat's own line the paw is on the ground,
        // further up the screen it bats at the air instead of reaching far behind.
        let toes = self.toes(p.aloft);
        let line = (4.2 - SEAT.y - toes.z * DOWN_COS) / DOWN_SIN - 4.5;
        let floor = toes.z * tall + p.lift;
        let y = ((up - floor * DOWN_COS) / DOWN_SIN).min(line);
        let z = (up - y * DOWN_SIN) / DOWN_COS;
        let own = v3(x, y, 0.0).yaw(-self.heading);
        let paw = v3((own.x / wide - toes.x) / self.long(0, p.aloft), own.y / wide / toes.y, (z - p.lift) / tall - toes.z);
        let can = v3(paw.x.clamp(10.0, 46.0), paw.y.clamp(-27.0, 27.0), paw.z.min(26.0));
        (can, can == paw)
    }

    /// Where it stands when its front paws, in the pose `p`, are both on the pointer.
    fn hanging(&self, pointer: V2, p: &Pose) -> V2 {
        let (m, toes) = (mix(p.paws[0], p.paws[1], 0.5), self.toes(p.aloft));
        let q = spot(p, self.heading, v3(m.x * self.long(0, p.aloft) + toes.x, m.y * toes.y, m.z + toes.z));
        pointer - v2(q.x, -(q.z * DOWN_COS + q.y * DOWN_SIN)) * self.scale
    }

    /// The pointer goes to and fro: a stroke, or enough to make it dizzy.
    fn feel(&mut self, dt: f32, pointer: V2) {
        self.clock += dt as f64;
        self.stroked += dt;
        let (now, p) = (self.clock, pointer * (1.0 / self.scale));
        if self.held || self.during(Act::Dizzy) { self.shake = Shake::both(p); return; }
        let speed = self.shake.iter_mut().filter_map(|s| s.at(now, p)).fold(0.0, f32::max);
        if speed > HARD { self.start(Act::Dizzy); self.stroked = 9.0; } else if speed > 0.0 { self.stroked = 0.0; }
    }

    fn purring(&self, pointer: V2) -> bool {
        // Leaving is not stroking.
        self.stroked < GLOW && (pointer - self.at).len() / self.scale < if self.stroked < 0.35 { TOUCH } else { 90.0 }
    }

    fn travel(&mut self, dt: f32, pointer: V2) {
        let forced = self.forced(pointer);
        if let Some(side) = forced { self.side = side; }
        let mut way = self.way(pointer, self.side);
        if !self.moving {
            let held = self.tapping() && self.t < TAP_OFF; // finish the tap first
            if held || v2(way.x / SLACK.x, way.y / SLACK.y).len() < 1.0 { return; }
            self.moving = true;
        }
        // Whichever side is clearly nearer, so that it never runs across the pointer.
        let other = self.way(pointer, -self.side);
        if forced.is_none() && other.len() + 10.0 < way.len() { (self.side, way) = (-self.side, other); }
        let left = way.len();
        let calm = self.hand.len() < if self.near { 38.0 } else { 25.0 } || self.asked.is_some() || self.tapping();
        self.near = calm && left < if self.near { NEAR_FACING } else { NEAR };

        let dir = way * (1.0 / left.max(1e-4));
        let mut speed = (left * PULL * self.eager + ARRIVE).min(TOP);
        if self.near { speed = speed.min(SIDLE / v2(dir.x, dir.y / DOWN_SIN).len()); }
        self.vel = self.vel + (dir * speed - self.vel) * (1.0 - (-dt * EAGER).exp());
        let step = self.vel * dt;
        let there = left < 0.5 || step.dot(dir) >= left;
        self.at = self.at + (if there { way } else { step }) * self.scale;
        if there { (self.moving, self.running, self.near, self.vel) = (false, false, true, v2(0.0, 0.0)); }
    }

    /// Turns like something with weight: it speeds up, slows down and stops, never at once.
    fn turn(&mut self, dt: f32) -> bool {
        let g = self.ground();
        let away = self.moving && !self.near;
        let want = if away { g.y.atan2(g.x) } else if self.side > 0.0 { -FACING } else { FACING - PI };
        let mut left = (want - self.heading + PI).rem_euclid(TAU) - PI;
        // About to turn right round: carry on the way it is turning, or else past the viewer, not with its back to them.
        if left.abs() > 2.4 && if self.spin.abs() > 1.0 { left * self.spin < 0.0 } else { (self.heading + left / 2.0).sin() > 0.0 } { left -= TAU * left.signum(); }
        // The head goes first and the body comes after.
        let lead = if away { 0.0 } else { (left * 0.45).clamp(-0.6, 0.6) };
        self.lead += (lead - self.lead) * (1.0 - (-dt * 14.0).exp());
        if left.abs() < 0.004 && self.spin.abs() < 0.03 && self.lead.abs() < 0.004 { (self.spin, self.lead) = (0.0, 0.0); return false; }
        let stiff = if away { 17.0 } else { 13.0 };
        let n = (dt * 240.0).ceil().max(1.0);
        for _ in 0..n as u32 {
            let h = dt / n;
            self.spin = (self.spin + (stiff * stiff * left - 2.0 * stiff * self.spin) * h).clamp(-13.0, 13.0);
            self.heading += self.spin * h;
            left -= self.spin * h;
        }
        self.heading = self.heading.rem_euclid(TAU);
        true
    }

    fn choose(&self, pointer: V2, hold: bool) -> Act {
        if hold { return Act::Hold; }
        if self.tapping() || self.during(Act::Dizzy) || self.during(Act::Roll) { return self.act; }
        if self.purring(pointer) { return Act::Purr; }
        if self.moving { return if self.running { Act::Run } else { Act::Walk }; }
        match self.rest {
            r if r < SIT => Act::Idle,
            r if r < TIRED => Act::Sit,
            r if r < TIRED + Act::Stretch.length() => Act::Stretch,
            _ => Act::Sleep,
        }
    }

    /// Paws stay where they stand while the body moves and turns over them, and catch up in steps, two at a time.
    /// Returns whether any paw is in the air.
    fn place(&mut self, dt: f32, to: &Pose) -> bool {
        if !self.placing {
            for i in 0..4 { let at = self.to_ground(self.shown.paws[i], i, self.shown.aloft); self.feet[i] = Foot { at, from: at, t: if at.z > 0.01 { 0.0 } else { 1.0 } }; }
            self.placing = true;
        }
        // Steps lead: they go to where the place will be a moment later.
        let (g, spin) = (self.ground(), self.spin);
        let tap = self.spot.filter(|_| self.tapping() && self.t < TAP_OFF);
        let place = |b: &Brain, i: usize, ahead: f32| {
            let p = b.to_ground(to.paws[i], i, 0.0);
            let c = b.centre();
            c + (p - c).yaw(spin * ahead) + v3(g.x, g.y, 0.0) * ahead
        };
        for i in 0..4 {
            if let Some((spot, _)) = tap.filter(|t| t.1.uses(i)) {
                // Up in one quick arc, down on the spot, and stay there. Two paws land side by side.
                let aside = match tap { Some((_, Button::Middle)) => if i == 0 { 4.5 } else { -4.5 }, _ => 0.0 };
                let target = self.reach(spot, to).0 + v3(0.0, aside, 0.0);
                let above = target + v3(-3.0, 0.0, 13.0);
                let own = if self.t < TAP_UP { mix(self.to_own(self.feet[i].from, i, to.aloft), above, smooth(0.0, TAP_UP, self.t)) } else { mix(above, target, smooth(TAP_UP, TAP_DOWN, self.t)) };
                self.feet[i].at = self.to_ground(own, i, to.aloft);
                self.feet[i].t = -1.0; // still tapping
            } else if self.feet[i].t < 1.0 {
                if self.feet[i].t < 0.0 { let at = self.feet[i].at; self.feet[i] = Foot { at, from: at, t: 0.0 }; }
                let t = (self.feet[i].t + dt / STEP).min(1.0);
                let goal = place(self, i, (1.0 - t) * STEP + STEP * 0.5);
                let f = &mut self.feet[i];
                f.t = t;
                f.at = mix(f.from, goal, smooth(0.0, 1.0, t));
                // One that hangs right above its place is only put down. Lifting it would look like a kick.
                let far = v2(goal.x - f.from.x, goal.y - f.from.y).len();
                f.at.z = lerp(f.from.z, goal.z, smooth(0.0, 1.0, t)) + 3.5 * smooth(1.0, LOOSE, far) * (PI * t).sin();
                if t >= 1.0 { f.at.z = goal.z; }
            }
        }
        let off = |b: &Brain, i: usize| if b.feet[i].t < 1.0 { 0.0 } else { (b.feet[i].at - place(b, i, 0.0)).len() };
        let air = |b: &Brain, pair: [usize; 2]| pair.iter().any(|&i| b.feet[i].t < 1.0);
        let pairs = [[0, 3], [1, 2]];
        let need = pairs.map(|p| p.iter().map(|&i| off(self, i)).fold(0.0, f32::max));
        let first = if need[0] >= need[1] { 0 } else { 1 };
        for k in [first, 1 - first] {
            // One pair at a time, unless the other one is about to overstretch.
            if need[k] > LOOSE && (!air(self, pairs[1 - k]) || need[k] > 15.0) {
                for i in pairs[k] { if self.feet[i].t >= 1.0 && off(self, i) > 1.0 { let at = self.feet[i].at; self.feet[i] = Foot { at, from: at, t: 0.0 }; } }
            }
        }
        self.feet.iter().any(|f| f.t < 1.0)
    }

    /// `dt` seconds have passed and the pointer is now at `pointer` (screen pixels).
    pub fn tick(&mut self, dt: f32, pointer: V2) -> Frame {
        // After a long sleep the clock must not leap, and a slow tick must not throw the cat across the screen.
        let (dt, pace) = (dt.clamp(0.0, 0.1), dt.clamp(0.0, 1.0 / 30.0));
        if dt > 0.0 {
            let now = (pointer - self.last) * (1.0 / dt / self.scale);
            self.hand = self.hand + (now - self.hand) * (1.0 - (-dt * 25.0).exp());
        }
        self.last = pointer;
        self.rest += dt;
        if (pointer - self.pointer).len() > if self.rest > SIT { 6.0 } else { 1.5 } { (self.pointer, self.rest) = (pointer, 0.0); }

        self.feel(dt, pointer);
        let dizzy = self.during(Act::Dizzy);
        if self.held { let from = *self.grip.get_or_insert(pointer); self.dragging |= (pointer - from).len() > GRIP * self.scale; }
        let mut hold = self.dragging && !dizzy;
        if hold && self.act != Act::Hold { hold = (self.hanging(pointer, &pose(Act::Hold, 0.0, self.bounce)) - self.at).len() / self.scale < CATCH + self.hand.len() * 0.2; }

        if hold { // carried along, see below
            if let Some(side) = self.forced(pointer) { self.side = side; }
            (self.moving, self.near, self.vel, self.asked, self.stroked) = (false, true, v2(0.0, 0.0), None, 9.0);
        } else if dizzy || self.purring(pointer) && !self.tapping() {
            self.moving = false;
            self.vel = self.vel * (-pace * 12.0).exp();
            self.at = self.at + self.vel * (pace * self.scale);
        } else { self.travel(pace, pointer); }
        if self.moving || hold || dizzy { self.rest = 0.0; }
        let turning = self.turn(pace);
        // Turning on the spot takes steps too.
        let speed = self.ground().len();
        self.running = self.moving && !self.near && v2(self.vel.x, self.vel.y * CLIMB).len() > if self.running { WALK_FROM } else { RUN_FROM };
        let stride = gait_stride(self.act);
        let hurry = if stride > 0.0 { speed * self.act.length() / stride } else { 0.0 };
        let reach = if self.act == Act::Walk { (hurry / QUICK_STEP).clamp(1.0, LONG_STEP) } else { 1.0 };
        self.t += if stride > 0.0 { pace * (hurry / reach).clamp(0.3, 2.9) } else { dt };
        self.faded += dt;
        self.wheel.1 += dt;
        if self.act == Act::Roll && self.t >= Act::Roll.length() && self.wheel.1 < SPUN && self.asked.is_none() {
            (self.t, self.forward) = (self.t - Act::Roll.length(), self.wheel.0);
        }
        let ready = !hold && !dizzy && !self.during(Act::Roll) && !self.tapping();
        if ready && self.asked.is_none() && self.wheel.1 < 0.15 && (!self.moving || self.near) { self.forward = self.wheel.0; self.start(Act::Roll); }

        if let Some((button, age)) = self.asked {
            self.rest = 0.0;
            let act = match button { Button::Left => Act::TapLeft, Button::Right => Act::TapRight, Button::Middle => Act::TapBoth };
            let free = !dizzy && !self.during(Act::Roll);
            // Held back by an edge of the screen it may not reach the pointer, and bats towards it.
            let best = !self.moving && self.screen.is_some();
            if free && (best || (!self.moving || self.near) && self.reach(pointer, &pose(act, TAP_DOWN, self.bounce)).1) {
                self.start(act);
                (self.asked, self.spot) = (None, Some((pointer, button)));
                if self.placing { for f in self.feet.iter_mut().enumerate().filter(|(i, _)| button.uses(*i)).map(|(_, f)| f) { *f = Foot { at: f.at, from: f.at, t: -1.0 }; } }
                else { self.place(0.0, &pose(act, 0.0, self.bounce)); }
            } else { self.asked = (age < PATIENCE).then_some((button, age + dt)); }
        }
        let act = self.choose(pointer, hold);
        let caught = act == Act::Hold && self.act != Act::Hold;
        if act != self.act { self.start(act); }
        if act == Act::Sleep { self.t = 0.0; } // a still picture, so nothing has to be drawn all night

        let mut to = pose(self.act, self.t, self.bounce);
        match self.act {
            Act::Roll if self.forward => { to = pose(self.act, Act::Roll.length() - self.t, self.bounce); to.tip += TAU; }
            Act::Dizzy if self.side < 0.0 => to = to.mirror(), // onto the side that shows its face
            Act::Hold => {
                // It hangs from its paws, so what is below trails behind.
                if caught { (self.swing, self.swinging) = (0.0, 0.0); }
                let want = (self.hand.x / 1000.0).clamp(-0.5, 0.5);
                self.swinging += ((want - self.swing) * 90.0 - self.swinging * 6.0) * pace;
                self.swing = (self.swing + self.swinging * pace).clamp(-0.7, 0.7);
                (to.tip, to.lean) = (-self.swing * self.heading.cos(), self.swing * self.heading.sin());
            }
            _ => {}
        }
        if reach > 1.0 {
            let stand = pose(Act::Idle, 0.0, self.bounce).paws;
            for (paw, s) in to.paws.iter_mut().zip(stand) { paw.x = s.x + (paw.x - s.x) * reach; }
        }
        let mut p = self.from.blend(&to, smooth(0.0, 0.18, self.faded));
        let quick = smooth(0.0, if self.tapping() { 0.05 } else { 0.16 }, self.faded);
        let mut stepping = false;
        if matches!(self.act, Act::Idle | Act::Sit | Act::Purr | Act::TapLeft | Act::TapRight | Act::TapBoth) || self.moving && self.near {
            if self.act != Act::Sit { to.paws = pose(Act::Idle, 0.0, self.bounce).paws; }
            (to.squash, to.lift, to.aloft) = (p.squash, p.lift, p.aloft); // what the body really does now
            stepping = self.place(pace, &to);
            p.paws = std::array::from_fn(|i| self.to_own(self.feet[i].at, i, p.aloft));
        } else {
            if self.placing { (self.placing, self.from, self.faded) = (false, self.shown, 0.0); }
            let quick = smooth(0.0, 0.16, self.faded);
            p.paws = std::array::from_fn(|i| mix(self.from.paws[i], to.paws[i], quick));
        }
        p.eyes = lerp(self.from.eyes, to.eyes, quick);
        self.shown = p;
        if hold {
            let to = self.hanging(pointer, &p);
            if caught { self.leap = self.at - to; }
            self.at = to + self.leap * (1.0 - smooth(0.0, JUMP, self.t));
        }
        p.head_yaw += self.lead;
        let wait = if self.moving || turning || stepping || self.tapping() || self.asked.is_some() || self.faded < 0.18 || matches!(self.act, Act::Hold | Act::Roll) { 0.0 } else {
            match self.act { Act::Sleep => f32::INFINITY, Act::Sit => 1.0 / 20.0, Act::Idle => 1.0 / 30.0, _ => 1.0 / 60.0 }
        };
        Frame { at: self.at, pose: p, heading: self.heading, act: self.act, wait }
    }
}

//! Poses: each is a formula of time, not a row of pictures.
use crate::math::*;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act { Idle, Walk, Run, TapLeft, TapRight, TapBoth, Hold, Roll, Purr, Dizzy, Sit, Stretch, Sleep }

impl Act {
    pub const ALL: [Act; 13] = [Act::Idle, Act::Walk, Act::Run, Act::TapLeft, Act::TapRight, Act::TapBoth, Act::Hold, Act::Roll, Act::Purr, Act::Dizzy, Act::Sit, Act::Stretch, Act::Sleep];
    /// Seconds for one round.
    pub fn length(self) -> f32 {
        match self {
            Act::Idle => 4.3, Act::Walk => 0.62, Act::Run => 0.38, Act::TapLeft | Act::TapRight => 0.45, Act::TapBoth => 0.5,
            Act::Hold => 1.1, Act::Roll => 0.6, Act::Purr => 1.6, Act::Dizzy => 2.8,
            Act::Sit => 5.0, Act::Stretch => 1.9, Act::Sleep => 3.9,
        }
    }
    pub fn loops(self) -> bool { !matches!(self, Act::TapLeft | Act::TapRight | Act::TapBoth | Act::Roll | Act::Dizzy | Act::Stretch) }
}

/// Everything the skeleton needs, in units, facing +x with +y to its left.
/// Paws are front left, front right, back left, back right; z = 0 is on the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub chest: V3, pub hip: V3, pub paws: [V3; 4], pub head: V3,
    pub head_yaw: f32, pub head_pitch: f32, pub head_roll: f32,
    pub lift: f32, pub squash: f32,
    /// Angle above straight back, sideways swing, and how much each joint bends further up.
    pub tail_up: f32, pub tail_sway: f32, pub tail_curl: f32,
    /// Ears laid back 0..1, eyes open 0..1, mouth open 0..1.
    pub ears: f32, pub eyes: f32, pub mouth: f32,
    /// The whole animal turned about its middle: nose up, and over to its right.
    pub tip: f32, pub lean: f32,
    /// How far it is rolled up into a ball, 0..1, for bodies too long to look like one by themselves.
    pub curl: f32,
    /// Off the ground, so without a shadow, 0..1. Closed eyes that smile, 0..1. Eyes that go round, 0..1, and how far round.
    pub aloft: f32, pub joy: f32, pub dizzy: f32, pub swirl: f32,
}

impl Pose {
    pub fn blend(&self, o: &Pose, t: f32) -> Pose {
        if t <= 0.0 { return *self; }
        if t >= 1.0 { return *o; }
        let f = |a, b| lerp(a, b, t);
        Pose {
            chest: mix(self.chest, o.chest, t), hip: mix(self.hip, o.hip, t), head: mix(self.head, o.head, t),
            paws: std::array::from_fn(|i| mix(self.paws[i], o.paws[i], t)),
            head_yaw: f(self.head_yaw, o.head_yaw), head_pitch: f(self.head_pitch, o.head_pitch), head_roll: f(self.head_roll, o.head_roll),
            lift: f(self.lift, o.lift), squash: f(self.squash, o.squash),
            tail_up: f(self.tail_up, o.tail_up), tail_sway: f(self.tail_sway, o.tail_sway), tail_curl: f(self.tail_curl, o.tail_curl),
            ears: f(self.ears, o.ears), eyes: f(self.eyes, o.eyes), mouth: f(self.mouth, o.mouth),
            tip: f(self.tip, o.tip), lean: f(self.lean, o.lean), curl: f(self.curl, o.curl), aloft: f(self.aloft, o.aloft),
            joy: f(self.joy, o.joy), dizzy: f(self.dizzy, o.dizzy), swirl: f(self.swirl, o.swirl),
        }
    }

    /// The same pose with left and right exchanged.
    pub fn mirror(&self) -> Pose {
        let m = |p: V3| v3(p.x, -p.y, p.z);
        let [a, b, c, d] = self.paws;
        Pose { chest: m(self.chest), hip: m(self.hip), head: m(self.head), paws: [m(b), m(a), m(d), m(c)],
            head_yaw: -self.head_yaw, head_roll: -self.head_roll, tail_sway: -self.tail_sway, lean: -self.lean, ..*self }
    }
}

const STAND: Pose = Pose {
    chest: v3(9.5, 0.0, 24.0), hip: v3(-11.0, 0.0, 22.5),
    paws: [v3(13.0, 6.5, 0.0), v3(13.0, -6.5, 0.0), v3(-13.5, 9.0, 0.0), v3(-13.5, -9.0, 0.0)],
    head: v3(15.0, 0.0, 55.0), head_yaw: 0.0, head_pitch: 0.0, head_roll: 0.0, lift: 0.0, squash: 0.0,
    tail_up: 0.75, tail_sway: 0.0, tail_curl: 0.28, ears: 0.0, eyes: 1.0, mouth: 0.0,
    tip: 0.0, lean: 0.0, curl: 0.0, aloft: 0.0, joy: 0.0, dizzy: 0.0, swirl: 0.0,
};

struct Gait { stride: f32, duty: f32, lift: f32, offsets: [f32; 4] }
const WALK: Gait = Gait { stride: 27.0, duty: 0.6, lift: 6.0, offsets: [0.0, 0.5, 0.56, 0.06] };
/// In a gallop both front paws reach and push almost together, then both hind paws. Further apart they would pedal.
const RUN: Gait = Gait { stride: 60.0, duty: 0.34, lift: 5.6, offsets: [0.0, 0.05, 0.52, 0.58] };

/// How far the ground moves during one round. The follower uses this to pick the playing speed, so paws never slide.
pub fn gait_stride(act: Act) -> f32 { match act { Act::Walk => WALK.stride, Act::Run => RUN.stride, _ => 0.0 } }

fn step(g: &Gait, leg: usize, phase: f32) -> V3 {
    let (p, reach) = ((phase + g.offsets[leg]).fract(), g.stride * g.duty * 0.5);
    let rest = STAND.paws[leg];
    if p < g.duty { return rest + v3(lerp(reach, -reach, p / g.duty), 0.0, 0.0); }
    let s = (p - g.duty) / (1.0 - g.duty);
    rest + v3(lerp(-reach, reach, smooth(0.0, 1.0, s)), 0.0, g.lift * (PI * s).sin())
}

/// Eyes shut for a moment around `at`.
fn blink(t: f32, at: f32) -> f32 { let d = ((t - at) / 0.09).abs(); if d < 1.0 { smooth(0.25, 1.0, d) } else { 1.0 } }

/// `bounce` is the character's own springiness, 1 being normal.
pub fn pose(act: Act, t: f32, bounce: f32) -> Pose {
    let len = act.length();
    let t = if act.loops() { t.rem_euclid(len) } else { t.clamp(0.0, len) };
    let phase = t / len;
    let wave = |n: f32, shift: f32| ((phase * n + shift) * TAU).sin();
    let mut p = STAND;
    match act {
        Act::Idle => {
            p.chest.z += 0.7 * wave(2.0, 0.0); p.head.z += 1.1 * wave(2.0, -0.08);
            p.head_roll = 0.05 * wave(1.0, 0.0); p.tail_sway = 0.45 * wave(2.0, 0.1); p.tail_curl += 0.05 * wave(1.0, 0.0);
            p.eyes = blink(t, 2.9);
        }
        Act::Walk => {
            p.paws = std::array::from_fn(|i| step(&WALK, i, phase));
            let hop = wave(2.0, 0.05) * bounce;
            p.chest.z += 1.3 * hop; p.hip.z -= 1.0 * hop; p.head.z += 1.6 * wave(2.0, -0.05) * bounce; p.head.x += 0.8 * wave(2.0, 0.2);
            p.head_roll = 0.05 * wave(1.0, 0.0) * bounce;
            p.tail_up = 0.95; p.tail_sway = 0.4 * wave(1.0, 0.1);
        }
        Act::Run => {
            // Gathering up, the hind paws land outside the front ones, as in a real gallop.
            p.paws = std::array::from_fn(|i| { let s = if i % 2 == 0 { 1.0 } else { -1.0 }; step(&RUN, i, phase) + if i < 2 { v3(4.0, -s, 0.0) } else { v3(-3.0, s * 1.5, 0.0) } });
            let rock = wave(1.0, 0.1) * bounce;
            p.chest = p.chest + v3(3.0, 0.0, 3.0 * rock); p.hip = p.hip + v3(-2.0 + 2.5 * rock, 0.0, 1.0 - 3.0 * rock);
            p.head = p.head + v3(5.0, 0.0, -2.5 + 2.6 * wave(1.0, 0.0) * bounce); p.head_pitch = 0.06 * rock;
            p.squash = 0.04 * wave(1.0, 0.35) * bounce;
            p.tail_up = 0.35 + 0.2 * rock; p.tail_curl = 0.08; p.tail_sway = 0.15 * wave(1.0, 0.0); p.ears = 0.55;
        }
        Act::TapLeft | Act::TapRight => {
            let (leg, side) = if act == Act::TapLeft { (0, 1.0) } else { (1, -1.0) };
            let up = smooth(0.0, 0.06, t) * (1.0 - smooth(0.24, len, t));
            let slap = smooth(0.07, 0.15, t) * (1.0 - smooth(0.24, len, t));
            let rest = p.paws[leg];
            p.paws[leg] = mix(mix(rest, v3(29.0, side * 11.0, 18.0), up), v3(34.0, side * 8.0, 3.0), slap);
            p.chest = p.chest + v3(3.0, 0.0, -1.5) * up; p.head = p.head + v3(3.5, side * -2.0, -2.0 - 2.0 * slap) * up;
            p.head_pitch = -0.12 * up; p.head_roll = side * 0.1 * up; p.squash = 0.05 * slap * bounce;
            p.tail_up += 0.35 * up; p.ears = -0.15 * up;
        }
        Act::TapBoth => {
            // Up on its hind legs, then down with both paws at once.
            let up = smooth(0.0, 0.06, t) * (1.0 - smooth(0.3, len, t));
            let slap = smooth(0.08, 0.17, t) * (1.0 - smooth(0.3, len, t));
            for (i, s) in [(0, 1.0), (1, -1.0f32)] { p.paws[i] = mix(mix(p.paws[i], v3(27.0, s * 8.0, 20.0), up), v3(34.0, s * 4.5, 3.0), slap); }
            let rear = up * (1.0 - slap);
            p.chest = p.chest + v3(3.0, 0.0, -2.5) * slap + v3(0.0, 0.0, 5.0) * rear; p.head = p.head + v3(4.0, 0.0, -4.5) * slap + v3(1.0, 0.0, 5.0) * rear;
            p.head_pitch = -0.14 * slap + 0.1 * rear; p.squash = 0.08 * slap * bounce; p.tail_up += 0.4 * up; p.ears = -0.15 * up;
        }
        Act::Hold => {
            // Both arms round the pointer, the rest hangs down and kicks a little.
            let kick = |shift: f32| 1.6 * wave(1.0, shift);
            p.chest = v3(4.0, 0.0, 41.0); p.hip = v3(-3.0, 0.0, 22.0); p.head = v3(7.0, 0.0, 71.0);
            p.paws = [v3(25.0, 4.0, 34.0), v3(25.0, -4.0, 34.0), v3(1.0 + kick(0.0), 7.5, 3.0 + kick(0.2)), v3(1.0 + kick(0.5), -7.5, 3.0 + kick(0.7))];
            p.tail_up = -0.75; p.tail_curl = 0.16; p.tail_sway = 0.3 * wave(1.0, 0.3); p.ears = 0.15; p.aloft = 1.0;
            p.head_roll = 0.04 * wave(1.0, 0.1);
        }
        Act::Roll => {
            // Curls up, goes over head first a little above the ground, and opens out again.
            let ball = smooth(0.0, 0.2, phase) * (1.0 - smooth(0.78, 1.0, phase));
            let curled = Pose {
                chest: v3(8.0, 0.0, 22.0), hip: v3(-9.0, 0.0, 22.0), head: v3(12.0, 0.0, 44.0), head_pitch: -0.45,
                paws: [v3(15.0, 7.0, 9.0), v3(15.0, -7.0, 9.0), v3(2.0, 10.0, 7.0), v3(2.0, -10.0, 7.0)],
                tail_up: 0.2, tail_curl: 0.5, curl: 1.0, eyes: 0.0, joy: 1.0, ears: 1.0, ..STAND
            };
            p = STAND.blend(&curled, ball);
            p.eyes = 1.0 - smooth(0.05, 0.25, ball);
            p.tip = -TAU * lerp(phase, smooth(0.0, 1.0, phase), 0.75);
            p.lift = 13.0 * (PI * phase).sin();
        }
        Act::Purr => {
            // Rubs its head to and fro and trembles with it.
            p.chest.z += 0.35 * wave(16.0, 0.0); p.hip.z += 0.35 * wave(16.0, 0.3);
            p.head = p.head + v3(1.5, 2.6 * wave(1.0, 0.0), 0.8 * wave(2.0, 0.1) + 0.3 * wave(16.0, 0.1));
            p.head_roll = 0.17 * wave(1.0, 0.03); p.head_pitch = 0.1;
            p.eyes = 0.0; p.joy = 1.0; p.squash = 0.02 * wave(2.0, 0.0) * bounce;
            p.tail_up = 1.15; p.tail_sway = 0.3 * wave(2.0, 0.0); p.tail_curl = 0.2;
        }
        Act::Dizzy => {
            // Sways, falls on its side, lies there with its eyes going round, gets up and shakes its head.
            let drunk = smooth(0.0, 0.12, t) * (1.0 - smooth(0.4, 0.6, t));
            let down = smooth(0.38, 0.72, t) * (1.0 - smooth(2.05, 2.45, t));
            let flat = Pose {
                chest: v3(8.0, 9.0, 25.0), hip: v3(-12.0, 10.0, 24.0), head: v3(16.0, 0.0, 53.0),
                paws: [v3(19.0, 9.0, 3.0), v3(21.0, 0.0, 6.0), v3(-13.0, 13.0, 3.0), v3(-10.0, 2.0, 6.0)],
                lean: -1.3, tail_up: 0.1, tail_sway: 0.4, tail_curl: 0.05, ears: 0.35, mouth: 0.35, ..STAND
            };
            p = STAND.blend(&flat, down);
            p.lean += 0.2 * drunk * (t * 17.0).sin();
            p.head_roll += 0.22 * drunk * (t * 17.0 + 0.8).sin();
            p.head_yaw = 0.4 * (t * 34.0).sin() * smooth(2.35, 2.45, t) * (1.0 - smooth(2.62, 2.78, t));
            for (leg, paw) in p.paws.iter_mut().enumerate() { paw.z += 1.2 * down * (t * 9.0 + leg as f32 * 1.7).sin().max(0.0); }
            p.dizzy = smooth(0.05, 0.2, t) * (1.0 - smooth(2.2, 2.4, t));
            p.swirl = t * 1.6;
        }
        Act::Sit => {
            p.chest = v3(4.0, 0.0, 28.0 + 0.5 * wave(2.0, 0.0)); p.hip = v3(-8.0, 0.0, 15.5);
            p.paws = [v3(11.0, 5.8, 0.0), v3(11.0, -5.8, 0.0), v3(4.0, 13.0, 0.0), v3(4.0, -13.0, 0.0)];
            p.head = v3(9.0, 0.0, 59.0 + 0.9 * wave(2.0, -0.08));
            p.head_yaw = 0.18 * wave(1.0, 0.0); p.head_roll = 0.06 * wave(1.0, 0.25);
            p.tail_up = 0.0; p.tail_sway = 2.0 + 0.16 * wave(2.0, 0.0); p.tail_curl = 0.03 + 0.03 * wave(2.0, 0.1);
            p.eyes = blink(t, 1.7).min(blink(t, 4.1));
        }
        Act::Stretch => {
            let e = smooth(0.0, 0.45, t) * (1.0 - smooth(1.4, len, t));
            let bow = Pose {
                chest: v3(8.0, 0.0, 14.5), hip: v3(-12.0, 0.0, 28.0),
                paws: [v3(30.0, 8.5, 0.0), v3(30.0, -8.5, 0.0), STAND.paws[2], STAND.paws[3]],
                head: v3(17.0, 0.0, 39.0), head_pitch: 0.28, tail_up: 1.35, tail_curl: 0.2, eyes: 0.0, mouth: 0.9, ears: 0.5, ..STAND
            };
            p = STAND.blend(&bow, e);
            p.eyes = 1.0 - smooth(0.1, 0.5, e); p.tail_sway = 0.2 * (t * 14.0).sin() * e;
        }
        Act::Sleep => {
            let breath = wave(1.0, 0.0);
            p.chest = v3(5.0, 2.0, 14.5 + 0.8 * breath); p.hip = v3(-15.0, 3.0, 16.0 + 1.1 * breath);
            p.paws = [v3(22.0, 9.0, 0.0), v3(20.0, -13.0, 0.0), v3(-6.0, 15.0, 0.0), v3(-6.0, -13.0, 0.0)];
            p.head = v3(14.0, -7.0, 28.0 + 0.5 * breath); p.head_roll = 0.2; p.head_pitch = -0.1; p.head_yaw = -0.12;
            p.tail_up = -0.1; p.tail_sway = -2.15; p.tail_curl = 0.0; p.ears = 0.25; p.eyes = 0.0;
        }
    }
    p
}

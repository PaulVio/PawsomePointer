//! The skeleton that all characters share: a pose and a character file become shapes with depth.
//! Body, legs, neck and tail are one surface. What is in front is decided by real depth, not by the order of drawing.
use crate::math::*;
use crate::motion::{pose, Act, Pose};
use crate::pack::*;
use crate::raster::*;

/// The picture one character needs so that no move is cut off, in units. `origin` is the ground between the paws,
/// from the lower left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room { pub w: f32, pub h: f32, pub origin: V2 }

pub fn room(c: &Character) -> Room {
    let (mut wide, mut low, mut high) = (0.0f32, 0.0f32, 0.0f32);
    let mut add = |p: V3, r: f32| { wide = wide.max(p.x.abs() + r); low = low.max(r - p.y); high = high.max(p.y + r); };
    for act in Act::ALL { for i in 0..12 { for k in 0..8 {
        let (mut p, heading) = (pose(act, act.length() * i as f32 / 12.0, c.motion.bounce), k as f32 / 8.0 * std::f32::consts::TAU);
        // Hanging on it swings to both sides.
        if act == Act::Hold { let a = (i % 3 - 1) as f32 * 0.7; (p.tip, p.lean) = (-a * heading.cos(), a * heading.sin()); }
        let scene = build(c, &p, heading);
        for q in scene.parts.iter().flat_map(|p| &p.limbs).flat_map(|l| &l.cones) { add(q.a, q.ra + scene.outline); add(q.b, q.rb + scene.outline); }
        for q in &scene.shadows { add(v3(q.at.x, q.at.y, 0.0), q.rx); }
    } } }
    // What lies between those moments, and where one move fades into the next.
    let margin = 6.0;
    Room { w: 2.0 * (wide + margin), h: low + high + 2.0 * margin, origin: v2(wide + margin, low + margin) }
}

const INK: Color = Color::hex(0x2E2430);
const WHITE: Color = Color::hex(0xFFFFFF);
const HEAD_R: f32 = 27.5;
// The camera looks down at the desk by about 28 degrees.
pub const DOWN_SIN: f32 = 0.479;
pub const DOWN_COS: f32 = 0.878;
const TO_EYE: V3 = v3(0.0, -DOWN_COS, DOWN_SIN);

/// Turns a spot or direction in the room into right, up, towards the viewer.
fn seen(p: V3) -> V3 { v3(p.x, p.z * DOWN_COS + p.y * DOWN_SIN, p.dot(TO_EYE)) }
fn flat(p: V3) -> V2 { let s = seen(p); v2(s.x, s.y) }
/// A point on the curve that leaves `a`, bends towards `b` and ends in `c`, passing through `b` halfway.
fn curve(a: V3, b: V3, c: V3, t: f32) -> V3 { let k = b * 2.0 - (a + c) * 0.5; mix(mix(a, k, t), mix(k, c, t), t) }

/// Strings balls together into one smooth limb. All spots are already in the room.
fn string(balls: &[(V3, f32, Color)]) -> Limb {
    let at = |i: usize| (seen(balls[i].0), balls[i].1, balls[i].2);
    let cones = if balls.len() == 1 { let (p, r, c) = at(0); vec![Cone { a: p, b: p, ra: r, rb: r, ca: c, cb: c }] }
        else { (1..balls.len()).map(|i| { let ((a, ra, ca), (b, rb, cb)) = (at(i - 1), at(i)); Cone { a, b, ra, rb, ca, cb } }).collect() };
    Limb { cones, tag: false, trunk: NONE, own: NONE, fade: None }
}

/// A flat mark lying on a surface at `at`, facing `n`. `a` and `b` are its half width and half height.
fn mark(at: V3, n: V3, up: V3, a: f32, b: f32, color: Color) -> Option<Decal> {
    if n.dot(TO_EYE) < 0.1 { return None; }
    let side = up.cross(n).unit();
    let up = n.cross(side);
    Some(Decal { at: flat(at), u: flat(side * a), v: flat(up * b), color, alpha: 1.0, shape: Shape::Disc })
}

/// The patches of a bicolor ragdoll, each with its eye in the lower inner corner.
static PATCHES: Mask = Mask { at: v2(0.62, 0.27), far: [0.581, 0.545, 0.521, 0.508, 0.497, 0.498, 0.510, 0.534, 0.581, 0.611, 0.525, 0.428, 0.380, 0.371, 0.366, 0.343, 0.334, 0.354, 0.416, 0.582, 0.752, 0.727, 0.682, 0.630], eye: v2(0.45, 0.12) };

/// The height the whole animal turns about when it rolls or falls over.
const MIDDLE: V3 = v3(0.0, 0.0, 27.0);
/// A direction on the animal, given as forward, left, up, as it points in the room.
fn aim(p: &Pose, heading: f32, d: V3) -> V3 { d.pitch(p.tip).roll(p.lean).yaw(heading) }
/// The same for a spot. Squash keeps the volume: lower means wider.
pub fn spot(p: &Pose, heading: f32, q: V3) -> V3 {
    let (tall, wide) = (1.0 - p.squash, 1.0 + p.squash * 0.5);
    let q = v3(q.x * wide, q.y * wide, q.z * tall);
    let q = if p.tip == 0.0 && p.lean == 0.0 { q } else { (q - MIDDLE).pitch(p.tip).roll(p.lean) + MIDDLE };
    (q + v3(0.0, 0.0, p.lift)).yaw(heading)
}

/// How far forward a body holds its front paws when it clings to something, against 1 for an ordinary one.
/// A long body has no longer arms for that, and a ball of fur has to reach out of itself.
pub fn clasp(c: &Character) -> f32 {
    if c.body.neck == 0.0 { c.body.length } else if c.coat.fluff > 0.0 { 1.4 } else { 1.15 }
}

/// How far smooth long fur closes over a body and its legs into one shape: 0 for all others.
fn flow(c: &Character) -> f32 { if c.body.neck > 0.0 && c.coat.fluff > 0.0 { 1.0 - c.coat.locks } else { 0.0 } }
/// The toes of a front leg, seen from the paw's own spot: how far ahead, how many times as far aside, and how high. `aloft` is 1 when it hangs.
pub fn toes(c: &Character, aloft: f32) -> V3 {
    let (flow, hangs) = (flow(c), flow(c) * aloft);
    v3(lerp(3.4, 3.5, hangs), c.body.girth * lerp(1.0, lerp(1.75, 2.15, aloft), flow), 4.8 + 2.6 * flow + 3.4 * hangs)
}

pub fn build(c: &Character, p: &Pose, heading: f32) -> Scene {
    let coat = &c.coat;
    let points = matches!(coat.pattern, Pattern::Points | Pattern::Ragdoll);
    let place = |q: V3| spot(p, heading, q);
    let aim = |d: V3| aim(p, heading, d);
    let way = |d: V3| seen(aim(d));
    let (girth, legs, fluff) = (c.body.girth, c.body.legs, coat.fluff);
    let sleek = c.body.neck > 0.0 && fluff == 0.0;
    // A long body draws itself in when it rolls up.
    let curl = if sleek { p.curl } else { 0.0 };
    // How far it hangs from its front paws, 0..1: a plush toy with a round belly, short legs under it, and an otter's tail going on where its back ends.
    let hang = p.aloft;
    let pom = c.body.neck > 0.0 && fluff > 0.0;
    // Such a ball reaches out of its fur, and is lit as one egg, also when it lies on its side.
    let one = if pom { hang.max(smooth(0.4, 1.1, p.lean.abs())) } else { hang };
    let long = lerp(c.body.length, c.body.length.min(0.8), curl);
    // Longer legs raise the body; paws stay on the ground.
    let raise = |q: V3| v3(q.x * long, q.y * girth, q.z + (legs - 1.0) * 14.0 * smooth(12.0, 24.0, q.z) + (girth - 1.0) * 5.0);
    let (chest, hip) = (raise(p.chest), raise(p.hip));
    // Long fur makes the chest and above all the neck thick, so the head runs down into the body.
    // A thick neck is as wide as the head and runs down into thicker shoulders; with long fur it all becomes one ball.
    let thick = c.body.neck;
    let (chest_r, hip_r) = ((12.0 + 2.8 * fluff) * girth + thick * (8.0 + 3.0 * fluff), (12.8 + 1.0 * fluff) * girth + thick * (5.0 + 4.5 * fluff));
    let hip_r = hip_r * lerp(1.0, if sleek { 0.95 } else if pom { 1.0 } else { 1.2 }, hang);
    let chest_r = chest_r * lerp(1.0, if sleek || pom { 1.0 } else { 1.15 }, hang);
    // Long fur without locks falls down smoothly: wider and wider from the head to the hips.
    let flow = flow(c);
    let (chest_r, hip_r) = (chest_r * lerp(1.0, 1.02, flow), hip_r * lerp(1.0, 1.08, flow));
    // On short thick legs, wide apart.
    let pad = 2.6 * flow;
    let swell = v3(0.0, 0.0, thick * (5.0 + 4.0 * fluff) + (3.5 - 4.0 * smooth(24.0, 17.0, p.hip.z) * smooth(20.0, 26.0, p.chest.z)) * flow); // what grows downwards must be lifted off the ground
    let (chest, hip) = (chest + swell + v3(3.0 * flow, 0.0, 0.0), hip + swell);
    let r = HEAD_R * c.head.size;
    let head = v3(p.head.x + p.chest.x * (long - 1.0) + (c.head.size - 1.0) * 6.0 + thick * (1.0 - fluff) * 4.0, p.head.y, p.head.z + chest.z - p.chest.z + (c.head.size - 1.0) * 20.0 - 18.0 * c.head.tuck * ((p.head.z - p.chest.z) / 31.0).clamp(0.0, 1.0)) + v3(3.0, 0.0, -11.0) * curl;
    let egg = |at: V3, axes: [V3; 3], color: Color| Paint { at: seen(place(at)), axes: axes.map(way), color, alpha: 1.0, soft: 0.0, tagged: false, trunk: false, wedge: false, taper: 0.0, mask: None };

    // --- Body, legs and tail: one skin ------------------------------------------------------------------------
    let neck = mix(chest, head, 0.45);
    let neck_r = lerp((11.0 + 7.0 * fluff) * girth, (0.92 * r).max(chest_r * 0.95), thick);
    // Long fur on a thick neck makes the ball wider than the bones inside it.
    let puff = 10.0 * fluff * thick;
    let mut trunk = vec![(place(hip), hip_r, coat.base), (place(mix(hip, chest, 0.5) - v3(0.0, 0.0, 0.8)), lerp(hip_r, chest_r, 0.5), coat.base), (place(chest), chest_r, coat.base), (place(neck), neck_r, coat.base.mix(coat.belly, if thick > 0.0 { 0.0 } else { fluff }))];
    if puff > 0.0 { // around the bones, so those need not be drawn
        let ball = |x: V3, r: f32, s: f32| (place(x + v3(0.0, s * puff, 0.0)), r, coat.base);
        let wide = lerp(0.8, 1.35, flow);
        let ruff = lerp(1.0, 1.4, flow);
        trunk = vec![ball(chest, chest_r, ruff), ball(hip, hip_r, wide), ball(hip, hip_r, -wide), ball(chest, chest_r, -ruff), trunk[3]];
        if flow > 0.0 { trunk.pop(); } // the cheeks already come down that far
    }
    // Short fur on a thick neck: narrow from the side, and one hollow line from the back of the head to the tail.
    // The balls hang below that line, each touching it, so whatever the pose the outline is the line itself.
    const NARROW: f32 = 0.76;
    // Its back slopes down to the hips.
    let rump_r = hip_r * if sleek { 0.72 } else { 1.0 };
    let rump = if sleek { hip - v3(0.0, 0.0, hip_r * NARROW - rump_r + 1.0) } else { hip };
    let thigh = rump + v3(4.0, 0.0, -2.0);
    let back: Vec<(V3, f32)> = if sleek {
        let left = v3(0.0, 1.0, 0.0);
        let nape_r = 0.93 * r;
        let low = mix(rump, chest, 0.52) + (chest - rump).unit().cross(left) * (chest_r * (NARROW + 1.9 * curl + 0.3 * hang)); // rolled up it bends the other way
        // Where a line from the lowest spot touches a ball: which way that is from the middle of the ball.
        let touch = |ball: V3, r: f32, s: f32| {
            let (u, sin) = ((ball - low).unit(), (r / (ball - low).len().max(1.0)).min(0.96));
            ball + (u.cross(left) * (s * (1.0 - sin * sin).sqrt()) - u * sin) * r
        };
        let (from, to) = (touch(rump, rump_r, -1.0), touch(head, nape_r, 1.0));
        const N: usize = 9;
        (0..=N).map(|i| {
            let t = i as f32 / N as f32;
            let ball = lerp(rump_r, nape_r, smooth(0.0, 1.0, t));
            let out = mix(low - from, to - low, t).unit().cross(left);
            (mix(mix(from, low, t), mix(low, to, t), t) - out * ball, ball)
        }).collect()
    } else { vec![] };
    let beside = |x: V3, s: f32| place(x + v3(0.0, s, 0.0));
    if fluff > 0.0 && thick == 0.0 { // a ruff from cheek to cheek that narrows all the way to the hips, so nothing pinches the neck
        let ruff = |s: f32| (place(mix(chest, head, 0.34) + v3(0.0, s * 12.5 * fluff, 0.0)), (10.0 + 8.5 * fluff) * girth, coat.belly);
        let flank = |s: f32| (place(hip + v3(1.0, s * 4.0 * fluff, 0.5)), hip_r, coat.base);
        trunk.extend([flank(1.0), ruff(1.0), ruff(-1.0), flank(-1.0)]);
    }
    let mut limbs = vec![string(&trunk)];
    if flow > 0.0 { limbs[0].cones.remove(1); } // from hip to hip: inside the two flanks
    if sleek { // only what can be seen: the last ball of the back is inside the head
        limbs[0] = string(&back[..back.len() - 1].iter().map(|&(x, r)| (place(x), r, coat.base)).collect::<Vec<_>>());
        for s in [1.0, -1.0, 0.0] {
            let side = |x: V3, r: f32, narrow: f32| (beside(x, s * (r - narrow)), narrow, coat.base);
            let line = [(beside(head - v3(0.0, 0.0, 0.08 * r), s * 2.0), 0.88 * r, coat.base), side(chest, chest_r, chest_r * NARROW), side(thigh, hip_r + hang, rump_r)];
            limbs[0].cones.extend(string(if s == 0.0 { &line[..2] } else { &line }).cones);
        }
    }
    let sock = match coat.pattern { Pattern::Tabby | Pattern::Tuxedo | Pattern::Ragdoll => coat.belly, Pattern::Points | Pattern::Fox | Pattern::Panda | Pattern::RedPanda => coat.pattern_color, _ => coat.base };
    // How far up the leg that colour comes, from the toes (1) to the body (0), and over what length it fades.
    let (sock_from, sock_fade) = match coat.pattern { Pattern::Points => (0.45, 0.45), Pattern::Fox => (0.5, 0.2), Pattern::Panda | Pattern::RedPanda => (0.1, 0.2), _ => (0.8, 0.05) };
    // A raised front leg of a sleek animal starts lower on the chest, clear of the throat: how far each is raised, 0..1.
    // Holding on, its arms come round from its flanks, so that no edge shows where they begin.
    let flank = if sleek { v3(2.0, 10.5, 1.0) } else { v3(1.0, 5.5 * girth, -3.0) };
    let shoulder = |i: usize| { let q = mix(v3(1.0, 5.5 * girth, -3.0), flank, hang); chest + if i == 0 { q } else { v3(q.x, -q.y, q.z) } };
    let grip = lerp(long, clasp(c), one);
    let raised = [0, 1].map(|i| { let paw = p.paws[i]; if sleek { 1.0 - smooth(0.35, 0.95, -(v3(paw.x * grip, paw.y * girth, paw.z + 5.2) - shoulder(i)).unit().z) } else { 0.0 } });
    let held = { let m = mix(p.paws[0], p.paws[1], 0.5); v3(m.x * grip, m.y * girth, m.z + 5.2) + v3(1.5, 0.0, 9.0) * (flow * hang) };
    for (i, paw) in p.paws.iter().enumerate() {
        let (front, side) = (i < 2, if i % 2 == 0 { 1.0 } else { -1.0 });
        let apart = girth * lerp(1.0, lerp(if front { 1.75 } else { 1.65 }, if front { 2.15 } else { 1.45 }, one), flow);
        let sole = v3(paw.x * if front { grip } else { long }, if flow > 0.0 { let most = if front && one == 0.0 { f32::MAX } else { 15.0 }; (paw.y * apart).clamp(-most, most) } else { paw.y * apart }, paw.z + 5.2 + pad);
        // Paws close to the belly, so that the chin has room.
        let sole = sole + v3(if front { -12.0 } else { -8.0 }, 0.0, 8.0) * curl;
        // Hanging, the hind legs dangle a little further out of the round belly than they stand.
        let out = if pom { 7.5 - 0.5 * flow } else if sleek { 10.0 } else { 10.0 * legs };
        // On its back such a ball stretches its front legs, or only two knobs would show.
        let sole = if front && pom { sole + (sole - shoulder(i)).unit() * (7.0 * (one - hang)) } else { sole };
        // Asleep it tucks its front paws under its chin.
        let doze = flow * (1.0 - one) * smooth(40.0, 32.0, p.head.z);
        let sole = if front { v3(lerp(sole.x, chest.x + chest_r * 0.95, doze), lerp(sole.y, p.head.y + side * 8.0, doze), sole.z) } else { sole };
        // White paws show best right under the chin.
        let sole = if front { sole + v3(1.5, 0.0, 9.0) * (flow * hang) } else { v3(sole.x + 3.0 * hang, sole.y * lerp(1.0, if sleek { 1.1 } else { 0.95 }, hang), lerp(sole.z, hip.z - hip_r - out + 5.1, hang)) };
        let top = if front { shoulder(i) - v3(0.0, 0.0, raised[i] * 10.0) } else { hip + v3(-0.5 + 2.0 * hang, side * (5.5 - if sleek { 0.0 } else { hang }) * girth, -2.0 - 2.0 * hang) };
        // Knees of the front legs point back, those of the hind legs forward.
        let knee = mix(top, sole, 0.55) + if front { v3(-1.2, side * 0.6, 0.0) } else { v3(3.2, side * 1.2, 0.0) };
        // The two legs on the far side stand in the shade of the body.
        let far = smooth(0.1, 0.8, -side * aim(v3(0.0, 1.0, 0.0)).dot(TO_EYE)) * if front && pom { 1.0 - lerp(0.5, 1.0, flow) * one } else { 1.0 } * (1.0 - 0.7 * flow);
        let dim = |c: Color, t: f32| c.mix(Color { r: (c.r as f32 * 0.9) as u8, g: (c.g as f32 * 0.82) as u8, b: (c.b as f32 * 0.81) as u8 }, far * smooth(0.2, 0.7, t));
        let (thick, thin) = if front { (if sleek { lerp(7.4 * girth, 10.5, hang) } else { 7.4 * girth + pad }, 5.5 + pad) } else { (lerp(9.0, 7.6, hang) * girth + pad, 5.7 + pad) };
        let steps: &[f32] = if flow > 0.0 { &[0.3, 0.68, 1.0] } else { &[0.0, 0.3, 0.5, 0.68, 0.88, 1.0] }; // the rest is deep in the fur
        let balls: Vec<_> = steps.iter().map(|&t| (place(curve(top, knee, sole, t)), lerp(thick, thin, smooth(0.0, 0.8, t)), dim(coat.base.mix(coat.belly, if front && pom { 0.8 * (one - hang) * (1.0 - smooth(0.5, 0.88, t)) } else { 0.0 }).mix(sock, smooth(sock_from, sock_from + sock_fade, t)), t)))
            .chain([(place(sole + if front { mix(v3(3.4, 0.0, -0.4), v3(2.0, 0.0, -6.0), flow * hang) } else { v3(3.4, 0.0, -0.4) }), 5.1 + pad, dim(sock, 1.0))]).collect();
        let mut leg = string(&balls);
        if one > 0.0 { leg.own = match (front, pom) { (true, true) => ALL, (true, false) => (0.3, 0.9), (false, true) => (0.6, 2.2), _ => (0.4, 1.8) }; }
        // Under long fur nobody sees where a leg begins.
        else if flow > 0.0 { leg.own = (0.25, 1.0); }
        // Its front legs grow out of the ruff: that goes on over them and fades out before the toes, wherever they point.
        if one > 0.0 && front && pom {
            let (paw, root) = (flat(place(sole)), flat(place(top)));
            let back = root - paw + v2(0.0, 3.0); // pointing at the viewer, the ruff is above it
            let u = back * (1.0 / back.len().max(1e-3));
            let (long, end) = if flow > 0.0 { (lerp(14.0, (0.55 * back.len()).clamp(9.0, 13.0), hang / one), lerp(-5.0, -3.4, hang / one)) } else { (lerp(6.5, (0.45 * back.len()).clamp(7.0, 12.0), hang / one), lerp(-4.5, -3.0, hang / one)) };
            leg.fade = Some(Fade { from: paw + u * lerp(40.0, long, one), to: paw + u * lerp(30.0, end, one), jag: lerp(3.0, 4.3, hang / one) * (1.0 - flow) });
        }
        limbs.push(leg);
    }
    let mut root_fur = vec![];
    let end = match coat.pattern { Pattern::Points | Pattern::Tabby | Pattern::Ragdoll | Pattern::RedPanda => coat.pattern_color, Pattern::Fox => coat.belly, _ => coat.base };
    {
        // Joints, total length, radius at the root, middle and tip, extra bend over the whole tail.
        let (n, len, radii, bend) = match c.tail.shape {
            TailShape::Thin => (10, 46.0, (5.4, 4.0, 3.6), 0.0),
            TailShape::Fluffy => (10, 43.0, (5.2, 8.6, 4.6), 0.0),
            TailShape::Curl => (10, 34.0, (5.6, 5.4, 4.2), 3.4),
            TailShape::Stub => (2, 9.0, (6.0, 7.4, 7.0), 0.0),
            // Long fur that falls forward over the back.
            TailShape::Plume => (12, 38.0, (8.5, 13.0, 10.5), -0.4),
            // Fat fur to a blunt end.
            TailShape::Bushy => (8, 60.0, (9.0, 14.8, 12.0), 0.0),
            // As thick as an arm to its round end.
            TailShape::Brush => (12, 42.0, (6.4, 10.2, 8.8), 0.0),
            // As thick as the body where it starts, like that of an otter.
            TailShape::Rudder => (12, 46.0, (9.0, 5.8, 2.6), 0.0),
        };
        // Rings need joints close together to have clean edges.
        let n = match coat.pattern { Pattern::RedPanda if n > 2 => 26, Pattern::Fox | Pattern::Points if n > 2 => 20, _ => n };
        let fat = 1.0 + if coat.pattern == Pattern::Fox { 0.25 } else { 0.18 * coat.fluff };
        let widest = if c.tail.shape == TailShape::Bushy { 0.7 } else { 0.5 };
        let radius = |t: f32| fat * if t < widest { lerp(radii.0, radii.1, smooth(0.0, widest, t)) } else { lerp(radii.1, radii.2, smooth(widest, 1.0, t)) };
        let root = if sleek { rump + v3(-rump_r * lerp(0.6, 0.25, hang), 0.0, (rump_r - radius(0.0)) * (1.0 - hang)) } else if c.tail.shape == TailShape::Stub { hip + v3(-hip_r * lerp(0.6, 0.75, hang), 0.0, hip_r * lerp(0.3, -0.35, hang)) } else { hip + v3(-hip_r * 0.6, 0.0, hip_r * 0.3) };
        let bend = bend * smooth(-0.05, 0.4, p.tail_up); // a curly tail relaxes when the animal sits or lies down
        let from = match coat.pattern { Pattern::Ragdoll => lerp(0.12, -0.3, thick), Pattern::Points => -0.08, Pattern::Fox => 0.74, Pattern::RedPanda => 0.88, _ if c.tail.shape == TailShape::Plume => 0.25, _ => 0.68 };
        let fade = match coat.pattern { Pattern::Tabby | Pattern::RedPanda => 0.06, Pattern::Fox => 0.1, _ if c.tail.shape == TailShape::Plume => 0.7, _ => 0.25 };
        let ring = coat.base.mix(coat.belly, 0.42);
        let end = if c.tail.shape == TailShape::Plume && end == coat.base { coat.base.mix(coat.belly, 0.7) } else { end };
        let color = |t: f32| if coat.pattern == Pattern::RedPanda && t > 0.12 && t < from && (t * n as f32).round() as i32 % 4 < 2 { ring } else { coat.base.mix(end, smooth(from, from + fade, t)) };
        let lifted = if c.tail.shape == TailShape::Plume { 0.7 * smooth(-0.05, 0.4, p.tail_up) } else { 0.0 };
        // A stub is too short to hang: it always points away from the body.
        let (lift, sway) = if c.tail.shape == TailShape::Stub { (p.tail_up.clamp(0.2, 0.8), p.tail_sway.clamp(-0.3, 0.3)) }
            // A heavy one trails behind, whatever the mood.
            else if c.tail.shape == TailShape::Rudder { (p.tail_up * 0.4 - 0.28, p.tail_sway) } else { (p.tail_up + lifted, p.tail_sway) };
        let bent = if c.tail.shape == TailShape::Rudder { p.tail_curl * 0.2 } else if c.tail.shape == TailShape::Bushy { 0.18 + p.tail_curl * lerp(0.2, 0.6, hang) } else { p.tail_curl };
        // A plume is carried low and to one side, or from the front it would stand on the head.
        let (lift, sway) = if c.tail.shape == TailShape::Bushy { {
            // It swings to where the viewer sees it from the side, and past the ears.
            let (sin, cos) = (heading + 0.35).sin_cos();
            let facing = smooth(0.6, 1.0, -heading.sin()) * (1.0 - hang);
            let aside = lerp(1.35, 2.1, facing) * (0.7 * sin * cos / (cos * cos + 0.06)).tanh();
            let free = 1.0 - smooth(0.5, 1.5, sway.abs());
            (lift.min(0.0) - (0.5 + 0.7 * facing) * free - 0.9 * (1.0 - free) + 0.1 * lift.max(0.0), sway + aside * free)
        } } else { (lift, sway) };
        let bent = if c.tail.shape == TailShape::Bushy { bent * (1.0 - smooth(0.5, 1.5, p.tail_sway.abs())) } else { bent };
        // Rolled up, it lies under the belly up to the nose. A fat one goes around the whole ball.
        let (lift, bent) = (lerp(lift, -1.1, curl), lerp(bent, -0.5, curl));
        let (lift, bent, sway) = if c.tail.shape == TailShape::Bushy { (lerp(lift, -1.3, p.curl), lerp(bent, -0.33, p.curl), sway * (1.0 - p.curl)) } else { (lift, bent, sway) };
        // Hanging, it goes on down where the back ends, and its tip turns out a little.
        let (lift, bent) = if sleek { (lerp(lift, -1.35, hang), lerp(bent, 0.03, hang)) } else { (lift, bent) };
        let (mut at, mut up, mut balls) = (root, lift, vec![(place(root), radius(0.0), color(0.0))]);
        for i in 0..n {
            let t = (i + 1) as f32 / n as f32;
            let side = sway * if c.tail.shape == TailShape::Bushy { 0.6 + 0.6 * t } else { 0.35 + t }; // the tip swings further than the root
            at = at + v3(-up.cos() * side.cos(), side.sin() * up.cos().abs().max(if c.tail.shape == TailShape::Bushy { 0.85 } else { 0.45 }), up.sin()) * (len / n as f32 * c.tail.length);
            at.z = at.z.max(radius(t) - 60.0 * if sleek { hang } else { 0.0 }); // lying on the ground is fine, going through it is not
            // The tail lies against the head, never inside it.
            let (gap, room) = (at - head, r * 1.12 + radius(t));
            if gap.len() < room { at = head + gap.unit() * room; }
            balls.push((place(at), radius(t), color(t)));
            up += (bent * 7.0 + bend) / n as f32;
        }
        if sleek && c.tail.shape == TailShape::Rudder { // the hips run out into it
            let (at, r, color) = balls[4];
            for s in [1.0, -1.0] { limbs[0].cones.extend(string(&[(beside(thigh, s * (hip_r + hang - rump_r)), rump_r, coat.base), (at, r - 0.3, color)]).cones); }
            limbs[0].cones.extend(string(&balls[..=4]).cones); // as part of the body, so no dent shows where it begins
            balls.drain(..4);
        }
        let mut tail = string(&balls);
        // Its dark fur only begins well away from the body. One soft ball of colour around the root shows no rings, as joints of many colours would.
        if coat.pattern == Pattern::Ragdoll && c.tail.shape == TailShape::Bushy {
            // Where the body hides its root the white goes on for longer, so that even there it is a pale tail that comes out.
            let long = 28.0 + 7.0 * smooth(0.6, 1.0, -heading.sin()).max(one).max(smooth(0.5, 1.5, p.tail_sway.abs()));
            root_fur.push(Paint { soft: 15.0, axes: [v3(long, 0.0, 0.0), v3(0.0, long, 0.0), v3(0.0, 0.0, 40.0)], ..egg(root, [TO_EYE; 3], coat.base) }); }
        if hang > 0.0 { tail.own = (0.0, if c.tail.shape == TailShape::Stub { 3.0 } else { 0.9 }); }
        limbs.push(tail);
    }
    let along = (chest - hip).unit();
    let top = { let z = v3(0.0, 0.0, 1.0); (z - along * z.dot(along)).unit() };
    let across = along.cross(top);
    let mut paints = vec![];
    let spine = |t: f32| (mix(hip, chest, t), lerp(hip_r, chest_r, t));
    // Pale from the chin down to the chest, on whatever part it falls.
    let throat = (thick > 0.0 && !sleek).then(|| Paint { soft: if fluff > 0.5 { 9.0 } else { 1.5 }, alpha: if fluff > 0.5 { 0.9 } else { 1.0 },
        ..{
            let up = (head - chest).unit();
            let out = v3(0.0, 1.0, 0.0).cross(up);
            egg(mix(chest, head, lerp(0.36, 0.1, fluff)) + out * (neck_r * 0.95), [out * (neck_r * 0.7), v3(0.0, neck_r * (0.68 + 0.4 * fluff + 0.2 * (1.0 - fluff)), 0.0), up * ((head - chest).len() * lerp(0.62, 0.75, fluff) + 6.0 * fluff)], coat.belly)
        } });
    // Pale fur belongs to the torso and must stay off a leg that passes in front of it.
    limbs[0].trunk = ALL;
    // Hanging, body and legs are lit as one plain egg, from under the chin to the lowest of the belly.
    // Smooth long fur is lit nearly that way in every pose, or the balls inside it would show.
    let form = if flow > 0.0 && one < 1.0 { Some({
        let (h, c) = (flat(place(hip)), flat(place(chest)));
        let (low, high) = (h.y.min(c.y) - hip_r, h.y.max(c.y) + chest_r);
        Form { at: v2((h.x + c.x) * 0.5, (low + high) * 0.5), along: v2(0.0, (high - low) * 0.5), wide: hip_r.max(chest_r) * 1.35 + (h.x - c.x).abs() * 0.5, much: 1.0 }
    }) } else { None }.or_else(|| (one > 0.0).then(|| {
        let (a, b) = (flat(place(hip - v3(0.0, 0.0, hip_r + 16.0))), flat(place(chest + v3(0.0, 0.0, 0.9 * chest_r))));
        Form { at: (a + b) * 0.5, along: (b - a) * 0.5, wide: hip_r.max(chest_r) * 1.35, much: one }
    }));
    limbs[0].own = ALL;
    // Once that is the light of all but the paws, little is left to smooth between so many balls, and leaving it out makes them quick to draw.
    let balls_lit = 1.0 - smooth(0.7, 1.0, one);
    paints.extend(throat.map(|t| Paint { trunk: true, ..t }));
    let mut bib = |a: f32, b: f32, soft: f32| {
        let (n, a, b) = (v3(0.8, 0.0, -0.6), a * coat.bib, b * coat.bib);
        // Hanging, no more of it shows than a spot below the paws, which fades out into the belly.
        let soft = soft.max(if pom { 9.0 } else { 4.0 } * one);
        paints.push(Paint { soft, trunk: true, ..egg(chest + n * (chest_r * 0.9), [n * 7.0, across * a, n.cross(across) * b], coat.belly) });
    };
    match coat.pattern {
        Pattern::Tuxedo => bib(9.0 * girth, 14.0 * girth, 0.0),
        Pattern::Ragdoll => bib(12.0 * girth, 17.0 * girth, 2.5),
        Pattern::Otter if thick > 0.0 => {} // the throat already comes down that far
        Pattern::Fox | Pattern::Otter => bib(9.0 * girth, 14.0 * girth, 1.5),
        Pattern::Panda | Pattern::RedPanda => {}
        _ => bib(8.0 * girth, 10.0 * girth, 1.2),
    }
    // White paws on a white belly: a soft shade around them, below above all, tells where they are.
    if flow > 0.0 && hang > 0.0 {
        let q = seen(place(held)) + v3(0.0, -7.0, 0.0);
        paints.push(Paint { at: q, axes: [v3(21.0, 0.0, 0.0), v3(0.0, 9.5, 0.0), v3(0.0, 0.0, 40.0)], color: coat.belly.mix(coat.nose, 0.4).mix(INK, 0.26), alpha: 0.9 * hang, soft: 6.0, tagged: false, trunk: true, wedge: false, taper: 0.0, mask: None });
    }
    match coat.pattern {
        Pattern::Tabby => for t in [0.0, 0.32, 0.62] { let (m, w) = spine(t); paints.push(egg(m + top * (w * 0.75), [along * 2.1, across * (w * 1.25), top * (w * 0.95)], coat.pattern_color)); },
        Pattern::Patches => for (t, k, s) in [(0.0, 0.8f32, 8.5), (0.9, -0.5, 9.0), (0.35, -1.5, 7.5), (0.7, 1.6, 7.0)] {
            let (m, w) = spine(t);
            let n = top * k.cos() + across * k.sin();
            paints.push(egg(m + n * w, [along * (s * girth), n.cross(along) * (s * 1.1 * girth), n * 7.0], coat.pattern_color));
        },
        Pattern::Ragdoll if thick == 0.0 => { let (m, w) = spine(0.35); paints.push(Paint { alpha: 0.4, soft: 5.0, ..egg(m + top * w, [along * 19.0, across * (w * 0.85), top * (w * 0.7)], coat.pattern_color) }); }
        // A band around the shoulders, and the legs hang from it.
        Pattern::Panda => {
            paints.push(Paint { soft: 0.8, ..egg(chest + along * 1.0, [along * (9.5 * girth), across * (chest_r * 1.8), top * (chest_r * 1.6)], coat.pattern_color) });
            paints.push(Paint { soft: 0.8, ..egg(chest + v3(0.9, 0.0, -0.2) * chest_r, [along * (chest_r * 1.1), across * (chest_r * 1.8), top * (chest_r * 1.4)], coat.pattern_color) });
        }
        // Dark from below, up to where the legs begin.
        Pattern::RedPanda => {
            paints.push(Paint { soft: 1.5, ..egg(mix(hip, chest, 0.5) - top * (chest_r * 1.0), [along * 34.0, across * (chest_r * 1.5), top * (chest_r * 0.85)], coat.pattern_color) });
            paints.push(Paint { soft: 1.5, ..egg(chest + v3(0.8, 0.0, -0.4) * chest_r, [along * 11.0, across * (chest_r * 1.8), top * (chest_r * 1.3)], coat.pattern_color) });
        }
        _ => {}
    }
    let mut body = Part { limbs, blend: 6.0 + if sleek { 7.0 * hang } else { 0.0 }, joint: JOINT, light: if sleek { 18.0 * balls_lit } else if pom { 11.0 * balls_lit } else { 11.0 } * hang, crease: lerp(0.9, lerp(0.85, 0.35, hang), flow * one), contact: 0.0, form, fuzz: None, paints, decals: vec![] };

    // --- Head -------------------------------------------------------------------------------------------------
    // Seen from the side the head turns a little to the viewer, so there is always a face to look at.
    let glance = p.head_yaw - 0.5 * heading.cos();
    let turn = |d: V3| d.roll(-p.head_roll).pitch(p.head_pitch).yaw(glance);
    let on = |x: f32, y: f32, z: f32| head + turn(v3(x, y, z) * r);        // a spot in head units
    let look = |x: f32, y: f32, z: f32| turn(v3(x, y, z)).unit();          // a direction
    let up = aim(turn(v3(0.0, 0.0, 1.0)));
    let cheek = 0.24 * c.head.cheeks;
    let k = r / 23.5;
    let muzzle = c.head.muzzle;
    let rise = 0.16 * flow; // of the whole face, which shortens the forehead
    let (muzzle_r, muzzle_at) = (0.33 * muzzle, v3(0.7 + 0.2 * c.head.snout - 0.12 * flow, 0.0, -0.36 + rise));
    let snout = if coat.pattern == Pattern::Points { coat.pattern_color } else { coat.belly };
    let crown = if coat.pattern == Pattern::Ragdoll { coat.belly } else { coat.base };
    let mut skin = vec![
        string(&[(place(on(0.0, cheek, -0.08)), 0.93 * r, crown), (place(on(0.0, -cheek, -0.08)), 0.93 * r, crown)]),
        string(&[(place(on(muzzle_at.x, 0.09 * muzzle, muzzle_at.z)), muzzle_r * r, snout), (place(on(muzzle_at.x, -0.09 * muzzle, muzzle_at.z)), muzzle_r * r, snout)]),
    ];
    if thick > 0.0 && !sleek { // The neck once more, as part of the head and a little thinner further down, so that no edge shows where the two meet.
        for s in [1.0, -1.0] {
            let out = v3(0.0, s * puff * lerp(1.0, 1.4, flow), 0.0);
            skin[0].cones.extend(string(&[(place(on(0.0, s * cheek, -0.08)), 0.93 * r, crown), (place(chest + out), chest_r - lerp(2.0, 0.3, flow), crown)]).cones);
            // Long fur falls from the cheeks straight down to the hips: no shoulder and no nape.
            if flow > 0.0 { skin[0].cones.extend(string(&[(place(on(0.0, s * cheek, -0.08)), 0.93 * r, crown), (place(hip + v3(0.0, s * puff * 1.35, 0.0)), hip_r - 0.4, crown)]).cones); }
        }
    }
    // Direction on the face: az to the left, el up. Cheeks push the surface outwards.
    let facet = |az: f32, el: f32| {
        let d = v3(el.cos() * az.cos(), el.cos() * az.sin(), el.sin());
        let shift = (d.y * 1.6).clamp(-1.0, 1.0) * cheek;
        (on(d.x * 0.93, d.y * 0.93 + shift, d.z * 0.93 - 0.08), look(d.x, d.y, d.z))
    };
    let face = |az: f32, el: f32, a: f32, b: f32, col: Color| { let (at, n) = facet(az, el); mark(place(at), aim(n), up, a, b, col) };
    let mut coats = vec![];
    // Colour on the fur of the head, `a` wide and `b` high.
    let spot_of = |az: f32, el: f32, lean: f32, a: f32, b: f32, color: Color, soft: f32| {
        let (at, n) = facet(az, el);
        let side = turn(v3(0.0, 0.0, 1.0)).cross(n).unit();
        let rise = n.cross(side);
        let (side, rise) = (side * lean.cos() + rise * lean.sin(), rise * lean.cos() - side * lean.sin());
        Paint { soft, ..egg(at, [side * a, rise * b, n * a.max(b)], color) }
    };
    if sleek { // Cheeks, chin and throat are one pale shape. It ends above the front legs, however high they are raised.
        let lift = raised[0].max(raised[1]);
        let high = r * lerp(0.8, 0.64, lift);
        let top = on(0.45, 0.0, lerp(-0.78, -0.6, lift));
        let low = r * 0.6;
        let z = (shoulder(0).z + low + 6.0 * lift).min(top.z - 1.1 * (high - low));
        let end = v3(chest.x + chest_r * 0.8, chest.y, z);
        let up = top - end;
        let side = up.cross(v3(1.0, 0.0, 0.0)).unit();
        coats.push(Paint { soft: 1.2, taper: high / low, ..egg(end, [side * low, up, side.cross(up.unit()) * low], coat.belly) });
    }
    let mut fur = |az: f32, el: f32, a: f32, b: f32, color: Color, soft: f32| coats.push(spot_of(az, el, 0.0, a, b, color, soft));
    match coat.pattern {
        Pattern::Tabby => {
            for (az, b) in [(-0.27, 5.5), (0.0, 7.5), (0.27, 5.5)] { fur(az, 0.92, 1.7 * k, b * k, coat.pattern_color, 0.0); }
            for s in [-1.0, 1.0f32] { for el in [-0.02, -0.3] { fur(s * 1.38, el, 5.4 * k, 1.5 * k, coat.pattern_color, 0.0); } }
        }
        Pattern::Patches => { fur(0.72, 0.66, 13.0 * k, 13.0 * k, coat.pattern_color, 0.0); fur(-2.3, 0.4, 11.0 * k, 11.0 * k, coat.pattern_color, 0.0); }
        Pattern::Points => fur(0.0, -0.12, 24.0 * k, 14.5 * k, coat.pattern_color, 1.5),
        Pattern::Tuxedo => fur(0.0, 0.36, 3.4 * k, 11.0 * k, coat.belly, 0.0),
        Pattern::Fox => {
            // White cheeks that reach up beside the eyes; the bridge between the eyes stays orange.
            for s in [-1.0, 1.0f32] { fur(s * 0.98, -0.3, 10.5 * k, 10.0 * k, coat.belly, 0.6); fur(s * 0.62, -0.6, 12.0 * k, 9.0 * k, coat.belly, 0.6); }
        }
        Pattern::RedPanda => for s in [-1.0, 1.0f32] {
            // A band along the edge of the face, from beside the eye to under the chin: white, and rust again further in.
            fur(s * 0.84, -0.34, 13.0 * k, 14.0 * k, coat.belly, 0.8);
            fur(s * 0.54, -0.12, 12.0 * k, 14.0 * k, coat.base, 0.8);
            fur(s * 0.46, 0.52, 5.4 * k, 3.6 * k, coat.belly, 0.8);
        },
        Pattern::Otter => {
            if !sleek { fur(0.0, -0.62, 17.0 * k, 11.0 * k, coat.belly, 1.2); }
            // On a thick neck the pale fur narrows from the cheeks into the throat without a step.
            let (az, el, a) = if thick > 0.0 { (0.72, -0.5, 13.0) } else { (0.95, -0.42, 14.0) };
            if !sleek { for s in [-1.0, 1.0f32] { fur(s * az, el, a * k, 11.0 * k, coat.belly, 1.2); } }
        }
        _ => {}
    }
    if !matches!(coat.pattern, Pattern::Points | Pattern::Ragdoll) {
        // The further it sticks out, the closer the pale fur keeps to the muzzle itself.
        let tight = 1.0 - 0.25 * c.head.snout;
        for (az, a) in [(-0.4, 7.0), (0.0, 9.5), (0.4, 7.0)] { if puff == 0.0 || az == 0.0 { fur(az * (1.0 - 0.6 * c.head.snout), -0.44, a * k * muzzle * tight, 7.0 * k * muzzle, coat.belly, 1.0 - 0.6 * c.head.snout); } }
    }
    // Drooping patches, one oval each that leans outwards, over the white of the muzzle.
    if coat.pattern == Pattern::Panda { for s in [-1.0, 1.0f32] { coats.push(spot_of(s * 0.56, -0.05, s * 0.5, 9.6 * k, 12.6 * k, coat.pattern_color, 0.4)); } }
    coats.extend(throat);
    // Bicolor: from the forehead a patch runs round the outside of each eye down to the cheek. Between the eyes and below them it is white.
    if coat.pattern == Pattern::Ragdoll { coats.push(Paint { soft: 1.2, mask: Some(&PATCHES), ..egg(on(0.0, 0.0, -0.08 + rise), [turn(v3(r, 0.0, 0.0)), turn(v3(0.0, r, 0.0)), turn(v3(0.0, 0.0, r))], coat.pattern_color) }); }
    // The stripe that runs from each eye past the mouth, over the white of the cheeks and the muzzle.
    if coat.pattern == Pattern::RedPanda { for s in [-1.0, 1.0f32] { coats.push(spot_of(s * 0.58, -0.42, 0.0, 2.8 * k, 8.5 * k, coat.base, 0.6)); } }

    let mut decals = vec![];
    let e = c.eyes.size * k;
    // Lines in very small eyes are thinner too, or they would run together.
    let fine = (c.eyes.size / 0.75).min(1.0);
    let shut = e.max(0.75 * k); // and shut they stay long enough to be seen
    // Beads are small, round and all dark, and sit close to the muzzle.
    let bead = c.eyes.shape == EyeShape::Bead;
    let (eye_az, eye_el) = if bead { (0.45, 0.0) } else { (lerp(0.475, 0.405, flow), 0.02 + rise) };
    let rim_color = if c.face().luma() < 0.15 { c.face() } else { INK };
    // The cheeks blush in the colour of the nose. A dark nose would look like dirt there.
    let blush = if coat.nose.luma() >= 0.35 { coat.nose } else if (coat.inner_ear.luma() < 0.5 || coat.inner_ear.luma() > 0.8) && coat.belly.luma() > 0.5 { Color::hex(0xE8948C) } else { coat.inner_ear };
    for s in [-1.0, 1.0f32] {
        if let Some(mut d) = face(s * 0.95, -0.36, 4.2 * k, 2.6 * k, blush).filter(|_| !matches!(coat.pattern, Pattern::Ragdoll | Pattern::Panda | Pattern::RedPanda | Pattern::Otter)) { d.alpha = 0.3; decals.push(d); }
        if aim(facet(s * eye_az, eye_el).1).dot(TO_EYE) < 0.22 { continue; } // a sliver at the edge of the face reads as a mistake
        if p.eyes < 0.2 {
            if let Some(mut d) = face(s * eye_az, eye_el - 0.05, 5.4 * shut, 3.6 * shut, if c.face().luma() < 0.35 { c.eyes.color } else { INK }) { if p.joy < 0.5 { d.v = d.v * -1.0; } d.shape = Shape::Arc(1.7 * k); decals.push(d); }
            continue;
        }
        let (a, b) = if bead && p.dizzy <= 0.5 { (4.2, 4.6) } else { (6.9, 8.7) };
        let Some(rim) = face(s * eye_az, eye_el, a * e, b * e * p.eyes, rim_color) else { continue };
        let inner = |a: f32, b: f32, color: Color| Decal { u: rim.u * a, v: rim.v * b, color, ..rim };
        if p.dizzy > 0.5 {
            // A spiral of half rings, each smaller than the last, that turns.
            decals.extend([rim, inner(0.86, 0.89, c.eyes.color.mix(WHITE, 0.55))]);
            let (sin, cos) = (s * p.swirl * std::f32::consts::TAU).sin_cos();
            let (u, v) = (rim.u * cos + rim.v * sin, rim.v * cos - rim.u * sin);
            for i in 0..4 {
                let (size, half) = (0.7 - 0.17 * i as f32, i % 2 == 1);
                decals.push(Decal { at: rim.at - u * if half { 0.17 } else { 0.0 }, u: u * size, v: v * if half { -size } else { size }, color: INK, shape: Shape::Arc(1.35 * k * fine), ..rim });
            }
            continue;
        }
        decals.push(rim);
        if !bead { decals.extend([inner(0.86, 0.89, c.eyes.color), inner(0.52, 0.66, INK)]); }
        let glint = |x: f32, y: f32, size: f32| Decal { at: rim.at + v2(-x * rim.u.len(), y * rim.v.len()), u: v2(size * rim.u.len() / a, 0.0), v: v2(0.0, size * e * p.eyes), color: WHITE, ..rim };
        if bead { decals.push(glint(0.3, 0.36, 1.35)); } else { decals.extend([glint(0.28, 0.42, 2.1), glint(-0.32, -0.38, 1.05)]); }
    }
    { // Nose and mouth sit on the front of the muzzle.
        let n = aim(look(1.0, 0.0, 0.05));
        let (front, bigger) = (muzzle_at.x + muzzle_r, 1.0 + 0.6 * c.head.snout);
        let line = if snout.luma() < 0.45 { snout.mix(WHITE, if snout.luma() < 0.15 { 0.0 } else { 0.4 }) } else { INK.mix(coat.nose, 0.8 * flow) };
        for s in [-1.0, 1.0].into_iter().filter(|_| c.head.mouth) {
            if let Some(mut d) = mark(place(on(front, s * 0.085, -0.36 + rise)), n, up, 2.0 * k, 2.1 * k, line) { d.v = d.v * -1.0; d.shape = Shape::Arc(lerp(1.15, 0.75, flow) * k); decals.push(d); }
        }
        if c.head.mouth && p.mouth > 0.05 { decals.extend(mark(place(on(front, 0.0, -0.49 + rise)), n, up, 2.6 * k, 3.4 * k * p.mouth, if snout.luma() < 0.15 { snout } else { Color::hex(0xA8454B) })); }
        decals.extend(mark(place(on(front, 0.0, -0.275 + rise + 0.06 * c.head.snout)), n, up, 2.5 * k * bigger, 1.7 * k * bigger, coat.nose));
    }

    // --- Ears -------------------------------------------------------------------------------------------------
    let mut flaps = vec![];
    for s in [1.0, -1.0f32] {
        let (size, out, back) = (c.ears.size, c.ears.spread, -0.42 * p.ears);
        let col = c.ears.color.unwrap_or(if coat.pattern == Pattern::RedPanda { coat.belly } else if points || matches!(coat.pattern, Pattern::Fox | Pattern::Panda) || (coat.pattern == Pattern::Patches && s > 0.0) { coat.pattern_color } else { coat.base });
        // Balls of the ear, then the pale inside: where, half width, half height.
        let (pts, inner): (Vec<(V3, f32)>, _) = match c.ears.shape {
            EarShape::Pointed => {
                let (a, b) = (v3(-0.04, s * 0.6 * out, 0.62), v3(back - 0.02, s * (0.6 * out + 0.2), 0.62 + 0.74 * size));
                // Long fur leaves only small round tips to be seen.
                if puff > 0.0 && coat.locks > 0.0 { let b = v3(back - 0.02, s * (0.6 * out + 0.12), 0.72 + 0.42 * size); (vec![(a, 0.32), (b, 0.13)], Some((mix(a, b, 0.75), 0.13, 0.17 * size, 0.24))) } else {
                (vec![(a, 0.36), (b, 0.07)], Some((mix(a, b, 0.5), 0.16, 0.28 * size, 0.2))) }
            }
            // Sides that bulge, a round tip, and white where it grows out of the head.
            EarShape::Curved => {
                let y = 0.6 * out;
                (vec![(v3(-0.05, s * y, 0.6), 0.34), (v3(-0.05, s * (y + 0.03), 0.6 + 0.16 * size), 0.34), (v3(-0.04 + back * 0.2, s * (y + 0.06), 0.6 + 0.33 * size), 0.285), (v3(-0.03 + back * 0.5, s * (y + 0.09), 0.6 + 0.5 * size), 0.2), (v3(-0.02 + back * 0.8, s * (y + 0.12), 0.6 + 0.68 * size), 0.09)], None)
            }
            EarShape::Round => { let a = v3(back * 0.4, s * 0.76 * out, 0.74); (vec![(a, 0.34 * size)], Some((a + v3(0.0, s * 0.05, 0.07), 0.2 * size, 0.2 * size, 0.33 * size))) }
            EarShape::Floppy => {
                // Down along the side of the head, so that the crown stays round.
                let a = v3(-0.02, s * 0.6 * out, 0.62);
                (vec![(a, 0.13), (a + v3(0.03 + back * 0.4, s * 0.39, -0.26), 0.2), (a + v3(0.1 + back, s * 0.52, -0.42 - 0.36 * size), 0.25)], None)
            }
            EarShape::Long => {
                let (a, b) = (v3(-0.06, s * 0.34 * out, 0.74), v3(back * 2.0 - 0.1, s * (0.34 * out + 0.16), 0.74 + 1.05 * size));
                // One piece that starts inside the skull, so that no edge shows at the root or halfway up.
                (vec![(v3(-0.04, s * 0.3 * out, 0.56), 0.225), (b, 0.165)], Some((mix(a, b, 0.6), 0.12, 0.4 * size, 0.22)))
            }
        };
        // Lower ears turn with the skull, which is wider than it is high.
        let (sin, cos) = (0.75 * c.ears.low).sin_cos();
        let sink = |q: V3| { let y = q.y * s; v3(q.x, s * (y * cos + (q.z + cheek) * sin), q.z * cos - y * sin) };
        let pts: Vec<_> = pts.into_iter().map(|(q, w)| (sink(q), w)).collect();
        let inner = inner.map(|(q, a, b, deep)| (sink(q), a, b, deep));
        // How much of the front of a curved ear is seen: there the dark fur is only a rim, at the back it is everywhere.
        let ahead = smooth(-0.05, 0.25, aim(look(1.0, s * 0.15, 0.0)).dot(TO_EYE));
        let behind = smooth(0.1, 0.5, aim(look(-1.0, s * 0.3, 0.0)).dot(TO_EYE));
        let shade = |i: usize| if c.ears.shape == EarShape::Curved { col.mix(crown, [1.0, 1.0 - 0.3 * behind, 0.0, 0.0, 0.0][i]) } else { col };
        let mut ear = string(&pts.iter().enumerate().map(|(i, &(q, w))| (place(on(q.x, q.y, q.z)), w * r, shade(i))).collect::<Vec<_>>());
        ear.tag = true;
        if let Some((q, a, b, deep)) = inner {
            let n = look(1.0, s * 0.2, 0.0);
            let lean = turn(v3(0.0, s * 0.24, 1.0)).unit();
            let alpha = smooth(-0.05, 0.25, aim(n).dot(TO_EYE)); // gone once the ear shows its back
            if alpha > 0.0 { coats.push(Paint { tagged: true, soft: 0.6, alpha, ..egg(on(q.x, q.y, q.z) + n * (deep * r), [lean.cross(n).unit() * (a * r), lean * (b * r), n * (deep * r * 0.95)], coat.inner_ear) }); }
        }
        if c.ears.shape == EarShape::Curved { // In front only the rim keeps its colour: white fur comes up from below, and the inside is a triangle as round as the ear.
            let (n, alpha) = (look(1.0, s * 0.15, 0.0), ahead);
            let at = |i: usize, out: f32| { let (q, w) = pts[i]; on(q.x, q.y, q.z) + n * (out * w * r) };
            // At the back the dark fur goes over into the white of the head, at the same height all round.
            if behind > 0.0 { coats.push(Paint { tagged: true, soft: 5.0, alpha: behind, ..egg(at(0, 0.0) - turn(v3(0.0, 0.0, 0.6 * r)), [turn(v3(1.3 * r, 0.0, 0.0)), turn(v3(0.0, 1.3 * r, 0.0)), turn(v3(0.0, 0.0, 0.84 * r))], crown) }); }
            if alpha > 0.0 {
                let (low, high) = (mix(at(1, 0.8), at(2, 0.8), 0.4), at(4, 0.4));
                let (up, wide) = (high - low, n.cross(high - low).unit());
                coats.push(Paint { tagged: true, soft: 1.8, alpha, ..egg(at(0, 0.9), [wide * (0.5 * r), up.unit() * (0.46 * r), n * (0.5 * r)], crown) });
                coats.push(Paint { tagged: true, soft: 0.7, alpha, taper: 0.22, ..egg(low, [wide * (0.215 * r), up * 0.95, n * (0.215 * r)], coat.inner_ear) });
            }
        }
        if c.ears.shape == EarShape::Floppy { flaps.push(Part { limbs: vec![ear], blend: 2.0, joint: JOINT, light: 0.0, crease: 0.0, contact: 0.45, form: None, fuzz: None, paints: vec![], decals: vec![] }) } else { skin.push(ear) }
    }
    // The outline of such a ball is ragged, as if made of locks, but for the muzzle.
    let fuzz = (puff > 0.0 && coat.locks > 0.0).then(|| Fuzz { at: flat(place(mix(mix(hip, chest, 0.5), head, 0.35))), deep: 3.4 * fluff * thick * coat.locks, bare: flat(place(on(muzzle_at.x + 0.25, 0.0, muzzle_at.z))), bare_r: 0.42 * r,
        paws: flat(place(held)), paws_r: 20.0 * one });
    body.fuzz = fuzz;
    // Short fur on a thick neck: head and body are one skin, so nothing can show where they meet.
    let mut top_parts = if sleek || flow > 0.0 {
        for (i, mut limb) in skin.into_iter().enumerate() {
            if i == 0 { limb.cones.append(&mut body.limbs[0].cones); body.limbs[0].cones = limb.cones; continue; }
            limb.trunk = if limb.tag { NONE } else { ALL };
            body.limbs.push(limb);
        }
        body.paints.extend(coats.into_iter().map(|c| Paint { trunk: !c.tagged, ..c }));
        // So many balls make up its torso that the folds between them have to be smoothed.
        (body.decals, body.blend, body.joint) = (decals, lerp(4.0, 6.0, flow), 4.0);
        if flow > 0.0 {
            body.light = 0.0;
            // The nearest first, so that those behind can be skipped.
            body.limbs[0].cones.sort_by(|a, b| (b.a.z + b.ra).max(b.b.z + b.rb).total_cmp(&(a.a.z + a.ra).max(a.b.z + a.rb)));
        }
        // The tail apart from it, or it would melt into the head when it stands behind it. Its root is in the body already.
        let tail = std::mem::replace(&mut body.limbs[5], Limb { cones: vec![], tag: false, trunk: NONE, own: NONE, fade: None });
        vec![Part { limbs: vec![tail], blend: if c.tail.shape == TailShape::Bushy { 6.0 } else { 4.0 }, joint: if c.tail.shape == TailShape::Bushy { 6.0 } else { JOINT }, light: 0.0, crease: 0.0, contact: 0.0, form, fuzz: None, paints: root_fur, decals: vec![] }]
    } else { vec![Part { limbs: skin, blend: 4.0, joint: JOINT, light: 0.0, crease: 0.0, contact: if thick > 0.0 { 0.55 * (1.0 - thick) } else { 0.55 - 0.3 * fluff }, form: None, fuzz, paints: coats, decals }] };
    top_parts.extend(flaps);

    // --- Collar -----------------------------------------------------------------------------------------------
    let collar: Vec<Part> = c.extras.collar.iter().flat_map(|&col| {
        // The half of a ring around the neck that faces the viewer.
        let axis = (neck - chest).unit();
        let mid = mix(chest, neck, 0.3) + v3(1.0, 0.0, 0.0);
        let side = axis.cross(v3(1.0, 0.0, 0.0)).unit();
        let front = side.cross(axis);
        let ring = |a: f32| (side * a.sin() + front * a.cos()) * (12.0 * girth);
        const N: usize = 20;
        let spots: Vec<V3> = (0..=N).map(|i| mid + ring(i as f32 / N as f32 * std::f32::consts::TAU)).collect();
        let faces_us = |q: V3| (place(q) - place(mid)).dot(TO_EYE) > -1.0;
        let limbs = spots.windows(2).filter(|w| faces_us(w[0]) && faces_us(w[1])).map(|w| string(&[(place(w[0]), 2.8, col), (place(w[1]), 2.8, col)])).collect();
        let band = Part { limbs, blend: 0.0, joint: JOINT, light: 0.0, crease: 0.0, contact: 0.25, form: None, fuzz: None, paints: vec![], decals: vec![] };
        let at = mid + ring(0.0) * 1.12 - axis * 3.2;
        let bell = Part { limbs: vec![string(&[(place(at), 3.5, Color::hex(0xF4C84A))])], blend: 0.0, joint: JOINT, light: 0.0, crease: 0.0, contact: 0.4, form: None, fuzz: None, paints: vec![], decals: vec![] };
        if faces_us(at) { vec![band, bell] } else { vec![band] }
    }).collect();

    // --- All together -----------------------------------------------------------------------------------------
    // Depth decides what shows; a head seen past raised hips just must not shade them.
    let past = place(hip).dot(TO_EYE) - place(head).dot(TO_EYE);
    for p in &mut top_parts { p.contact *= 1.0 - smooth(8.0, 18.0, past); }
    let mut parts = vec![body];
    parts.extend(collar);
    parts.append(&mut top_parts);

    let ground = |a: V3, rx: f32| { let q = place(a); Shadow { at: flat(v3(q.x, q.y, 0.0)) + v2(3.0, -1.5), rx, ry: rx * 0.56, alpha: 0.16 * (1.0 - p.aloft) } };
    let mut shadows = if p.aloft >= 1.0 { vec![] } else { vec![ground(mix(chest, hip, 0.1), 21.0 * girth), ground(mix(chest, hip, 0.9), 21.0 * girth)] };
    if head.z < 40.0 || p.lean.abs() > 0.8 { shadows.push(ground(head, 25.0 * c.head.size)); }
    Scene { parts, outline: 2.0, outline_color: Color::hex(0xFFFDF8), shadows }
}

//! Drawing on the CPU: round shapes with depth, melted into one surface, then colour, light, outline and shadow.
use crate::four::{lerp4, smooth4, B4, F4, N4, P4};
use crate::math::{smooth, v2, v3, V2, V3};
use crate::pack::Color;

/// Two balls and everything between them. x is right, y is up, z comes towards the viewer.
#[derive(Clone, Copy, Debug)]
pub struct Cone { pub a: V3, pub b: V3, pub ra: f32, pub rb: f32, pub ca: Color, pub cb: Color }
/// Cones joined end to end: a leg, a tail, a torso. `tag` marks an ear, for paint that may only land there.
/// Between two places on its length, 0 to 1, it goes over from the torso to a limb: `trunk` for the paint that belongs to the torso,
/// `own` for light, which is that of the `Form` of its part before and that of its own balls after.
/// A `fade` does the same by the place in the picture instead, for a limb that may point at the viewer.
#[derive(Clone, Debug)]
pub struct Limb { pub cones: Vec<Cone>, pub tag: bool, pub trunk: (f32, f32), pub own: (f32, f32), pub fade: Option<Fade> }
/// From where to where in the picture a limb goes over from the torso to itself, in pointed locks of fur up to `jag` long.
#[derive(Clone, Copy, Debug)]
pub struct Fade { pub from: V2, pub to: V2, pub jag: f32 }
impl Fade {
    /// 1 where it still looks like the torso, 0 where it does not any more, and further down below that.
    #[inline]
    fn left(&self, p: V2) -> f32 {
        let (d, q) = (self.to - self.from, p - self.from);
        let l = d.len().max(1e-3);
        1.0 - (d.dot(q) / l - self.jag * lock(d.cross(q) / l)) / l
    }
}
/// The outline of a row of locks, 0 between them and up to 1 at their tips. No two are alike.
#[inline]
fn lock(across: f32) -> f32 {
    let t = across / 5.0 + 0.5;
    let n = t.floor();
    (0.7 + 0.3 * (n * 2.4 + 1.0).sin()) * (1.0 - (2.0 * (t - n) - 1.0).abs())
}
/// One plain egg in the picture plane that a part is lit as, so that no light tells which balls it is made of.
/// `along` is its half length, `wide` its half width, `much` how far it replaces the light of the balls, 0 to 1.
#[derive(Clone, Copy, Debug)]
pub struct Form { pub at: V2, pub along: V2, pub wide: f32, pub much: f32 }
/// Colour inside an egg-shaped piece of space, so it wraps around whatever surface passes through it.
/// `tagged` paint only lands on ears, `trunk` paint only on the torso and not on a leg in front of it.
/// A `wedge` is a triangle instead: its tip is `at`, the second axis runs to its base, the first is half the base.
/// With a `taper` it is what a skin around two balls holds: one at `at`, as wide as the first and third axis, and one at the end of the second, so many times as wide.
/// With a `mask` it is the skin of a head instead: the axes run forward, left and up from its middle, and the mask tells which directions have the colour.
#[derive(Clone, Copy, Debug)]
pub struct Paint { pub at: V3, pub axes: [V3; 3], pub color: Color, pub alpha: f32, pub soft: f32, pub tagged: bool, pub trunk: bool, pub wedge: bool, pub taper: f32, pub mask: Option<&'static Mask> }
/// An outline on a head, the same on both halves. Angles from straight ahead, sideways and up: `at` is a spot inside it,
/// `far` how far the outline is from there in every direction, starting sideways and going round over the top.
/// The fur is darkest around the `eye` and fades out above and at the side; the edge along the nose stays clear.
#[derive(Debug)]
pub struct Mask { pub at: V2, pub far: [f32; 24], pub eye: V2 }
impl Mask {
    /// The direction of `at`, and how far the furthest of the outline is from it.
    fn cap(&self) -> (V3, f32) {
        let (a, e) = (self.at.x, self.at.y);
        (v3(e.cos() * a.cos(), e.cos() * a.sin(), e.sin()), self.far.iter().fold(0.0, |m: f32, f| m.max(*f)))
    }
    /// How much of the colour a direction has. `soft` is how wide the clear edge is.
    #[inline]
    fn cover(&self, x: f32, y: f32, z: f32, soft: f32) -> f32 {
        let flat = x.hypot(y);
        let (dx, dy) = (y.abs().atan2(x) - self.at.x, z.atan2(flat) - self.at.y);
        let t = (dy.atan2(dx) / std::f32::consts::TAU).rem_euclid(1.0) * 24.0;
        let (i, f) = (t as usize, t.fract());
        let [a, b, c, d] = [23, 0, 1, 2].map(|k| self.far[(i + k) % 24]);
        let d = dx.hypot(dy) - (b + 0.5 * f * (c - a + f * (2.0 * a - 5.0 * b + 4.0 * c - d + f * (3.0 * (b - c) + d - a))));
        let soft = soft * (1.0 + 3.4 * smooth(-0.1, 0.4, dx + 0.5 * dy));
        if d >= soft { return 0.0; }
        let away = v2(dx, dy) + self.at - self.eye;
        (1.0 - smooth(-soft, soft, d)) * (1.0 - 0.5 * smooth(0.2, 0.9, away.len()))
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Disc,
    /// The half of a ring that `v` points to, drawn as a line this many units thick.
    Arc(f32),
}
/// A flat mark such as an eye. `u` and `v` are the half axes, already flattened by the viewing angle.
#[derive(Clone, Copy, Debug)]
pub struct Decal { pub at: V2, pub u: V2, pub v: V2, pub color: Color, pub alpha: f32, pub shape: Shape }
/// Cuts the outline into locks of fur that fall down on both sides of `at`, at most `deep` units. Around the muzzle at `bare` it stays smooth, and so do paws held out of the fur at `paws`.
#[derive(Clone, Copy, Debug)]
pub struct Fuzz { pub at: V2, pub deep: f32, pub bare: V2, pub bare_r: f32, pub paws: V2, pub paws_r: f32 }
/// The first limb is the core; the others melt into it over `blend` units but stay apart from each other,
/// with a shaded edge of strength `crease` where one passes in front of another. Within a limb folds are smoothed over `joint` units, and their light alone over another `light` units. `contact` is how much shadow the part drops on what is behind it.
#[derive(Clone, Debug)]
pub struct Part { pub limbs: Vec<Limb>, pub blend: f32, pub joint: f32, pub light: f32, pub crease: f32, pub contact: f32, pub form: Option<Form>, pub fuzz: Option<Fuzz>, pub paints: Vec<Paint>, pub decals: Vec<Decal> }
#[derive(Clone, Copy, Debug)]
pub struct Shadow { pub at: V2, pub rx: f32, pub ry: f32, pub alpha: f32 }
/// Where parts overlap the one nearer to the viewer shows; at about the same depth the later one does.
#[derive(Clone, Debug)]
pub struct Scene { pub parts: Vec<Part>, pub outline: f32, pub outline_color: Color, pub shadows: Vec<Shadow> }
/// `scale` is pixels per unit; `origin` is where unit (0, 0) sits, in units from the bottom left corner.
#[derive(Clone, Copy, Debug)]
pub struct View { pub scale: f32, pub origin: V2 }

/// For `trunk` and `own` of a limb: the torso from end to end, and none of it.
pub const ALL: (f32, f32) = (2.0, 3.0);
pub const NONE: (f32, f32) = (-2.0, -1.0);

const TILE: usize = 8;
/// Where the light comes from: upper left, in front. Length 1.
const LIGHT: V3 = v3(-0.442, 0.695, 0.567);
/// What is left of each colour in full shade: warm, so blue and green go down more than red.
const SHADE: [f32; 3] = [0.86, 0.77, 0.78];
const CONTACT_REACH: f32 = 8.0;
const CREASE_REACH: f32 = 4.0;
const CONTACT_FALL: V2 = v2(-1.5, 4.0);
/// How deep the folds between the joints of one limb are smoothed.
pub const JOINT: f32 = 1.2;
/// Over how many units one part passes from behind another to in front of it.
const PASS: f32 = 5.0;

/// A `Form` with its square roots already taken.
#[derive(Clone, Copy)]
struct Plain { at: V2, side: V2, dir: V2, x: V2, y: V2, much: f32 }
impl Plain {
    fn new(f: &Form) -> Plain {
        let l = f.along.len().max(1e-3);
        let dir = f.along * (1.0 / l);
        let side = v2(dir.y, -dir.x);
        Plain { at: f.at, side, dir, x: side * (1.0 / f.wide), y: dir * (1.0 / l), much: f.much }
    }
    /// Which way it faces here: over its edge it faces sideways.
    #[inline(always)]
    fn faces(&self, p: P4) -> N4 {
        let q = p.from(self.at);
        let (x, y) = (q.along(self.x), q.along(self.y));
        let rr = x * x + y * y;
        let over = rr.gt(F4::all(1.0));
        let (k, z) = (over.pick(1.0 / rr.max(F4::all(1.0)).sqrt(), F4::all(1.0)), (1.0 - rr).max(F4::all(0.0)).sqrt());
        let (x, y) = (x * k, y * k);
        N4::new(self.side.x * x + self.dir.x * y, self.side.y * x + self.dir.y * y, z)
    }
}

/// A cone with its square roots already taken.
#[derive(Clone, Copy)]
struct Ready { limb: u32, a: V2, dir: V2, h: f32, ra: f32, rb: f32, sin: f32, cos: f32, za: f32, zb: f32, front: f32, m0: f32, near: f32, taper: f32, d2: f32, side: f32, ca: [f32; 4], cb: [f32; 4], own: (f32, f32), plain: bool }
impl Ready {
    fn new(c: &Cone, limb: u32, tag: (f32, f32), own: (f32, f32)) -> Ready {
        let (a, b) = (v2(c.a.x, c.a.y), v2(c.b.x, c.b.y));
        let (d, h) = (b - a, (b - a).len());
        let color = |c: Color, tag: f32| [c.r as f32, c.g as f32, c.b as f32, tag];
        let inside = h <= (c.ra - c.rb).abs() + 1e-4; // seen end on, one circle covers the other
        let sin = if inside { 0.0 } else { (c.ra - c.rb) / h };
        let (o, taper) = (c.b.z - c.a.z, c.ra - c.rb);
        let m0 = h * h + o * o;
        let d2 = m0 - taper * taper;
        Ready {
            limb, a, dir: if h > 1e-4 { d * (1.0 / h) } else { v2(1.0, 0.0) }, h: if inside { -h } else { h }, ra: c.ra, rb: c.rb, sin, cos: (1.0 - sin * sin).sqrt(),
            za: c.a.z, zb: c.b.z, front: (c.a.z + c.ra).max(c.b.z + c.rb), near: 0.0, m0, taper, d2, side: d2 - o * o, ca: color(c.ca, tag.0), cb: color(c.cb, tag.1), own, plain: own == (0.0, 0.0),
        }
    }
    /// Distance to the outline in the picture plane, negative inside.
    #[inline]
    fn distance(&self, p: V2) -> f32 {
        let q = p - self.a;
        let (x, y) = (self.dir.cross(q).abs(), self.dir.dot(q));
        let end = |h: f32, r: f32| (x * x + (y - h) * (y - h)).sqrt() - r;
        if self.h <= 0.0 { return if self.ra >= self.rb { end(0.0, self.ra) } else { end(-self.h, self.rb) }; }
        let k = self.cos * y - self.sin * x;
        if k < 0.0 { end(0.0, self.ra) } else if k > self.cos * self.h { end(self.h, self.rb) } else { x * self.cos + y * self.sin - self.ra }
    }
    /// The same for four spots at once.
    #[inline(always)]
    fn distances(&self, p: P4) -> F4 {
        let q = p.from(self.a);
        let (x, y) = (q.across(self.dir).abs(), q.along(self.dir));
        let end = |h: f32, r: f32| (x * x + (y - h) * (y - h)).sqrt() - r;
        if self.h <= 0.0 { return if self.ra >= self.rb { end(0.0, self.ra) } else { end(-self.h, self.rb) }; }
        let k = self.cos * y - self.sin * x;
        let (low, high) = (k.lt(F4::all(0.0)), k.gt(F4::all(self.cos * self.h)));
        let side = x * self.cos + y * self.sin - self.ra;
        if !(low | high).any() { return side; }
        low.pick(end(0.0, self.ra), high.pick(end(self.h, self.rb), side))
    }
    /// The surface point nearest to the viewer, worked out exactly. Next to the cone it falls away steeply instead of stopping.
    /// With `FORM` it is lit as if it faced the way of `form`, as far as it has no light of its own.
    #[inline(always)]
    fn surface<const FORM: bool>(&self, p: P4, steep: f32, form: N4) -> Hit {
        let q = p.from(self.a);
        let hit = |z: F4, n: N4, t: F4| Hit { z, n: if !FORM { n } else if self.plain { form } else { form.to(n, self.own.0 + (self.own.1 - self.own.0) * t) }, c: std::array::from_fn(|i| self.ca[i] + (self.cb[i] - self.ca[i]) * t) };
        let (zero, one) = (F4::all(0.0), F4::all(1.0));
        // The side: a slanted cone that touches both balls. Seen end on it has none.
        let (b, o) = (self.dir * self.h.abs(), self.zb - self.za);
        let (mut on, mut sz, mut sn, mut st) = (B4::NO, zero, form, zero);
        if self.side > 1e-4 {
            let (m1, m5) = (q.along(b), q.square());
            // A ray straight at the picture, starting level with ball a.
            let k1 = o * m1 - o * self.taper * self.ra;
            let k0 = self.d2 * m5 - m1 * m1 + 2.0 * m1 * self.taper * self.ra - self.m0 * self.ra * self.ra;
            let h = k1 * k1 - k0 * self.side;
            let z = (h.max(zero).sqrt() + k1) / self.side;
            let y = m1 - self.ra * self.taper + z * o;
            on = h.ge(zero) & y.gt(zero) & y.lt(F4::all(self.d2));
            if on.any() {
                (sz, st) = (self.za + z, y / self.d2);
                if !(FORM && self.plain) {
                    let n = N4::new(self.d2 * q.x - b.x * y, self.d2 * q.y - b.y * y, self.d2 * z - o * y);
                    sn = n.times(1.0 / n.len().max(F4::all(1e-6)));
                }
                if on.every() { return hit(sz, sn, st); }
            }
        }
        // Otherwise one of the balls.
        let e = q.from(b);
        let (ha, hb) = (self.ra * self.ra - q.square(), self.rb * self.rb - e.square());
        let (za, zb) = (self.za + ha.max(zero).sqrt(), self.zb + hb.max(zero).sqrt());
        let (in_a, in_b) = (ha.gt(zero), hb.gt(zero));
        let a = in_a & (!in_b | za.ge(zb));
        let (ka, kb) = (1.0 / self.ra, 1.0 / self.rb);
        let mut z = a.pick(za, zb);
        let mut n = N4::pick(a, N4::new(q.x * ka, q.y * ka, (za - self.za) * ka), N4::new(e.x * kb, e.y * kb, (zb - self.zb) * kb));
        let mut t = a.pick(zero, one);
        let inside = on | a | in_b;
        if !inside.every() {
            // Outside: from the nearest edge downhill.
            let h = self.h.abs();
            let u = if h > 1e-3 { (q.along(self.dir) / h).clamp(0.0, 1.0) } else { zero };
            let off = P4 { x: q.x - b.x * u, y: q.y - b.y * u };
            let d = off.square().sqrt().max(F4::all(1e-4));
            let down = self.za + (self.zb - self.za) * u - (d - (self.ra + (self.rb - self.ra) * u)).max(zero) * steep;
            (z, n, t) = (inside.pick(z, down), N4::pick(inside, n, N4::new(off.x / d, off.y / d, zero)), inside.pick(t, u));
        }
        if on.any() { (z, n, t) = (on.pick(sz, z), N4::pick(on, sn, n), on.pick(st, t)); }
        hit(z, n, t)
    }
}
/// Four spots of a surface. The fourth of `c` tells what was hit: 1 an ear, -1 the torso, 0 anything else.
#[derive(Clone, Copy)]
struct Hit { z: F4, n: N4, c: [F4; 4] }
impl Hit {
    #[inline(always)]
    fn pick(on: B4, a: Hit, b: Hit) -> Hit { Hit { z: on.pick(a.z, b.z), n: N4::pick(on, a.n, b.n), c: std::array::from_fn(|i| on.pick(a.c[i], b.c[i])) } }
    /// Part of the way to another.
    #[inline(always)]
    fn to(self, o: Hit, t: F4) -> Hit { Hit { z: lerp4(self.z, o.z, t), n: self.n.to(o.n, t), c: std::array::from_fn(|i| lerp4(self.c[i], o.c[i], t)) } }
}

/// How surely this is the torso: where a leg melts into it, paint ends well before the leg.
#[inline(always)]
fn torso(hit: &Hit) -> F4 { smooth4(0.5, 0.95, -hit.c[3]) }

struct Egg { at: V3, inv: [V3; 3], thin: f32, color: [f32; 3], alpha: f32, soft: f32, tagged: bool, trunk: bool, reach: f32, wedge: Option<[f32; 3]>, taper: Option<[f32; 5]>, mask: Option<(&'static Mask, V3, f32)> }
impl Egg {
    fn new(p: &Paint) -> Egg {
        let l = p.axes.map(|a| a.len().max(1e-3));
        Egg { at: p.at, inv: std::array::from_fn(|i| p.axes[i] * (1.0 / (l[i] * l[i]))), thin: l[0].min(l[1]).min(l[2]), color: floats(p.color), alpha: p.alpha, soft: p.soft, tagged: p.tagged, trunk: p.trunk, reach: if p.mask.is_some() { 2.4 * l[1] + p.soft } else if p.taper > 0.0 { l[1] + l[0] * p.taper.max(1.0) } else if p.wedge { l[0].hypot(l[1]) } else { l[0].max(l[1]).max(l[2]) } + p.soft,
            wedge: p.wedge.then(|| [1.0 / (1.0 / l[0]).hypot(1.0 / l[1]), l[1], l[2]]),
            taper: (p.taper > 0.0).then(|| { let sin = (l[0] * (1.0 - p.taper) / l[1]).clamp(-0.99, 0.99); [l[0], l[0] * p.taper, l[1], sin, (1.0 - sin * sin).sqrt()] }), mask: p.mask.map(|m| { let (mid, far) = m.cap(); (m, mid, (far * 1.1 + 3.2 * p.soft / l[0]).min(3.1).cos()) }) }
    }
    #[inline(always)]
    fn cover(&self, p: N4, scale: f32) -> F4 {
        let q = p.from(self.at);
        let (x, y, z) = (q.along(self.inv[0]), q.along(self.inv[1]), q.along(self.inv[2]));
        let edge = |d: F4| if self.soft <= 0.0 { (0.5 - d * scale).clamp(0.0, 1.0) } else { 1.0 - smooth4(-self.soft, self.soft, d) };
        if let Some((m, mid, edge)) = self.mask {
            let look = |x: F4, y: F4, z: F4| {
                let away = N4::new(x, y.abs(), z).along(mid).lt(edge * (x * x + y * y + z * z).sqrt()).bits(); // most of the body faces elsewhere
                if away == 15 { return F4::all(0.0); }
                let (x, y, z, soft) = (x.get(), y.get(), z.get(), self.soft * self.inv[0].len());
                F4::of(std::array::from_fn(|i| if away >> i & 1 == 1 { 0.0 } else { m.cover(x[i], y[i], z[i], soft) }))
            };
            let here = look(x, y, z);
            // Over its edge the skin falls away steeply, past the middle of the head and into the face on the other side. That is not seen from here.
            let deep = (self.at.z - p.z).max(F4::all(0.0));
            if !(here.gt(F4::all(0.0)) & deep.gt(F4::all(0.0))).any() { return here; }
            return here.min(look(x + deep * self.inv[0].z, y + deep * self.inv[1].z, z + deep * self.inv[2].z));
        }
        if let Some([slope, long, deep]) = self.wedge {
            return edge((((x * x + 0.004).sqrt() - y) * slope).max((y - 1.0) * long).max((z.abs() - 1.0) * deep));
        }
        if let Some([low, high, long, sin, cos]) = self.taper {
            let (x, y) = ((x * x + z * z).sqrt() * low, y * long);
            let along = cos * y - sin * x;
            let end = |y: F4, r: f32| (x * x + y * y).sqrt() - r;
            return edge(along.lt(F4::all(0.0)).pick(end(y, low), along.gt(F4::all(cos * long)).pick(end(y - long, high), x * cos + y * sin - low)));
        }
        let l = (x * x + y * y + z * z).sqrt();
        // How fast l grows here tells how wide one unit is, so thin stripes keep clean edges.
        let [i, j, k] = self.inv;
        let g = N4::new(i.x * x + j.x * y + k.x * z, i.y * x + j.y * y + k.y * z, i.z * x + j.z * y + k.z * z).len() / l.max(F4::all(1e-4));
        edge((l - 1.0) / g.max(F4::all(1e-4)).min(F4::all(1.0 / self.thin)))
    }
}

struct Mark { at: V2, iu: V2, iv: V2, ends: [V2; 2], color: [f32; 3], alpha: f32, shape: Shape, reach: f32 }
impl Mark {
    fn new(d: &Decal) -> Option<Mark> {
        let det = d.u.cross(d.v);
        if det.abs() < 1e-3 || d.alpha <= 0.0 { return None; }
        let line = if let Shape::Arc(w) = d.shape { w } else { 0.0 };
        Some(Mark {
            at: d.at, iu: v2(d.v.y, -d.v.x) * (1.0 / det), iv: v2(-d.u.y, d.u.x) * (1.0 / det), ends: [d.at + d.u, d.at - d.u],
            color: floats(d.color), alpha: d.alpha, shape: d.shape, reach: (d.u.dot(d.u) + d.v.dot(d.v)).sqrt() + line,
        })
    }
    #[inline(always)]
    fn distance(&self, p: P4) -> F4 {
        let q = p.from(self.at);
        let (x, y) = (q.along(self.iu), q.along(self.iv));
        let l = (x * x + y * y).sqrt().max(F4::all(1e-5));
        let (u, v) = (x / l, y / l);
        let slope = P4 { x: self.iu.x * u + self.iv.x * v, y: self.iu.y * u + self.iv.y * v }.square().sqrt(); // how fast l grows per unit here
        let d = (l - 1.0) / slope;
        let Shape::Arc(w) = self.shape else { return d };
        let [a, b] = self.ends.map(|e| p.from(e).square().sqrt());
        y.ge(F4::all(0.0)).pick(d.abs() - w / 2.0, a.min(b) - w / 2.0)
    }
}

/// A stretch of a shared list: from, to.
type Span = (usize, usize);
/// `middle` is how near the centre of its biggest ball is.
/// `low` is how far back its core goes.
struct Layer { low: f32, cones: Span, eggs: Span, marks: Span, blend: f32, crease: f32, contact: f32, middle: f32, form: Option<Plain>, fuzz: Option<Fuzz>, trunk: bool, joint: f32, light: f32, fades: Vec<Option<Fade>> }
/// What of a layer reaches into the current tile.
/// `front` is the nearest it can possibly come.
struct Near { layer: usize, cones: Span, eggs: Span, marks: Span, front: f32 }

fn floats(c: Color) -> [f32; 3] { [c.r as f32, c.g as f32, c.b as f32] }
#[inline(always)]
fn tint(c: &mut [F4; 3], to: [F4; 3], t: F4) { for i in 0..3 { c[i] = c[i] + (to[i] - c[i]) * t; } }

/// Outline of a whole part. Every limb melts into the first one, the core, but not into the others.
/// Below `enough` the point is well inside, and how far makes no difference to the picture.
#[inline(always)]
fn field(cones: &[Ready], blend: f32, p: P4, enough: f32) -> F4 {
    let melt = |a: F4, b: F4| { let h = (blend - (a - b).abs()).max(F4::all(0.0)); a.min(b) - if blend > 0.0 { h * h * 0.25 / blend } else { h } };
    let (mut all, mut core) = (F4::all(f32::MAX), F4::all(f32::MAX));
    for limb in cones.chunk_by(|a, b| a.limb == b.limb) {
        let mut d = F4::all(f32::MAX);
        for c in limb { d = d.min(c.distances(p)); if d.le(F4::all(enough)).every() { return d; } }
        if limb[0].limb == 0 { (core, all) = (d, d); } else { all = all.min(melt(core, d)); }
    }
    all
}
/// How deep the gaps between locks of fur are here. Each lock is a tooth whose tip points down, and no two are alike.
/// Above, where the ears are, and below, where the feet are, the outline stays as it is.
fn gap(p: V2, fuzz: Fuzz) -> f32 {
    let bare = smooth(fuzz.bare_r, fuzz.bare_r + 5.0, (p - fuzz.bare).len()) * if fuzz.paws_r > 0.0 { smooth(fuzz.paws_r * 0.65, fuzz.paws_r, (p - fuzz.paws).len()) } else { 1.0 };
    if bare <= 0.0 { return 0.0; }
    let q = p - fuzz.at;
    let turn = q.x.abs().atan2(q.y); // 0 above, a half turn below
    let t = turn * 4.6;
    let (tooth, f) = (t.floor(), t - t.floor());
    let long = 0.62 + 0.38 * (tooth * 2.4 + if q.x < 0.0 { 1.0 } else { 0.0 }).sin();
    let edge = if f < 0.72 { 1.0 - f / 0.72 } else { (f - 0.72) / 0.28 };
    // The gaps are equally deep, the tips are not equally long.
    fuzz.deep * (1.0 - long * (1.0 - edge)) * smooth(0.85, 1.25, turn) * (1.0 - smooth(2.6, 2.9, turn)) * bare
}
/// The visible surface of a whole part, joined the same way but in depth, and how much a nearer limb shades it.
#[inline]
fn surface(cones: &[Ready], l: &Layer, p: P4, steep: f32, scale: f32) -> (Hit, F4) {
    match l.form {
        Some(f) => surface_lit::<true>(cones, l, p, steep, scale, f.faces(p), f.much),
        None => surface_lit::<false>(cones, l, p, steep, scale, N4::new(F4::all(0.0), F4::all(0.0), F4::all(1.0)), 0.0),
    }
}
/// Kept apart from `surface_lit`, which is quicker without it, and few limbs fade.
#[cold]
#[inline(never)]
fn fade(hit: Hit, f: Option<Fade>, p: P4, form: Option<(N4, f32)>) -> Hit {
    let Some(f) = f else { return hit };
    let there = hit.z.gt(F4::all(f32::MIN));
    let left = F4::of(std::array::from_fn(|i| f.left(p.at(i))));
    let Hit { z, n, c: [r, g, b, _] } = hit;
    // The fourth as `torso` reads it.
    Hit::pick(there, Hit { z, n: form.map_or(n, |(form, much)| n.to(form, much * smooth4(-0.35, 0.65, left))), c: [r, g, b, -(0.5 + 0.45 * left).clamp(0.0, 1.0)] }, hit)
}
fn surface_lit<const FORM: bool>(cones: &[Ready], l: &Layer, p: P4, steep: f32, scale: f32, form: N4, much: f32) -> (Hit, F4) {
    let Layer { joint, light, blend, crease, ref fades, .. } = *l;
    let faded = !fades.is_empty();
    let (zero, least) = (F4::all(0.0), F4::all(f32::MIN));
    let nothing = Hit { z: least, n: N4::new(zero, zero, F4::all(1.0)), c: [zero; 4] };
    let k = blend.max(0.01);
    // Joints of one limb only share light and colour: pushing the surface out there would give a tail ribs.
    let join = |a: Hit, b: Hit, k: f32, tint: f32, swell: bool| {
        let (only_b, only_a) = (a.z.le(b.z - k), b.z.le(a.z - k));
        if only_b.every() { return b; }
        if only_a.every() { return a; }
        let w = 0.5 + 0.5 * (b.z - a.z) / k;
        let z = if swell { lerp4(a.z, b.z, w) + k * 0.5 * w * (1.0 - w) } else { a.z.max(b.z) };
        let t = if tint < k { (0.5 + 0.5 * (b.z - a.z) / tint).clamp(0.0, 1.0) } else { w };
        let both = Hit { z, n: a.n.to(b.n, w), c: std::array::from_fn(|i| lerp4(a.c[i], b.c[i], t)) };
        if !(only_a | only_b).any() { return both; }
        Hit::pick(only_b, b, Hit::pick(only_a, a, both))
    };
    let fold = k.min(joint) + light;
    // `top` is the number of the limb in front.
    let (mut all, mut core, mut top, mut own, mut bare) = (nothing, nothing, zero, zero, B4::YES);
    for limb in cones.chunk_by(|a, b| a.limb == b.limb) {
        // What cannot reach the front is not worth working out.
        let floor = core.z - k;
        let mut hit = nothing;
        for c in limb {
            let hidden = F4::all(c.front).lt(floor.max(hit.z - fold)) | F4::all(c.near).lt(hit.z - fold);
            if hidden.every() { continue; }
            let joined = join(hit, c.surface::<FORM>(p, steep, form), fold, joint, false);
            hit = if hidden.any() { Hit::pick(hidden, hit, joined) } else { joined };
        }
        if faded { hit = fade(hit, fades[limb[0].limb as usize], p, FORM.then_some((form, much))); }
        if limb[0].limb == 0 { (core, all) = (hit, hit); continue; }
        let id = F4::all(limb[0].limb as f32);
        let mine = smooth4(-k, k, hit.z - core.z);
        // Where nothing of it shows it has no say either.
        let here = !(hit.z.eq(least) & core.z.gt(least)) & mine.gt(zero);
        if !here.any() { continue; }
        let melted = join(core, hit, k, k, true);
        let nearer = melted.z.gt(all.z);
        let joined = join(all, melted, JOINT, JOINT, false);
        // Only the core so far.
        let (first, more) = (here & bare, here & !bare);
        bare = bare & !here;
        if !more.any() {
            let up = first & nearer;
            (top, own, all) = (up.pick(id, top), up.pick(mine, own), Hit::pick(first, joined, all));
            continue;
        }
        // Where only one of the two really comes out of the core, it melts in as if it were alone.
        let both = smooth4(0.0, 0.3, own.min(mine));
        let soft = all.to(joined, smooth4(0.0, 0.3, mine));
        let before = all;
        all = Hit::pick(first, joined, Hit::pick(more, soft, all));
        let cross = more & both.gt(zero);
        let up = (first & nearer) | (more & !cross & mine.gt(own));
        let (old_top, old_own) = (top, own);
        (top, own) = (up.pick(id, top), up.pick(mine, own));
        if !cross.any() { continue; }
        // The nearer of two limbs covers the other up to its own outline, with a clean edge.
        let there = |id: F4| cones.iter().fold(zero, |t, c| { let on = id.eq(F4::all(c.limb as f32)); if on.any() { on.pick(t.max((0.5 - c.distances(p) * scale).clamp(0.0, 1.0)), t) } else { t } });
        let cover = there(nearer.pick(id, old_top));
        // Behind that outline lies the other limb or the core, or nothing at all, and nothing has no colour to mix in.
        let rest = there(nearer.pick(old_top, id)).max(there(zero)) * (1.0 - cover);
        let cover = rest.gt(zero).pick(cover / (cover + rest), F4::all(1.0));
        let w = nearer.pick(cover, 1.0 - cover);
        all = Hit::pick(cross, soft.to(before.to(melted, w), both), all);
        own = cross.pick(lerp4(old_own, mine, w), own);
        top = (cross & w.gt(F4::all(0.5))).pick(id, top);
    }
    // Where one leg passes behind another, the edge of the nearer one drops a little shadow on it.
    let mut dark = zero;
    if crease > 0.0 && own.gt(zero).any() {
        for c in cones.iter().filter(|c| c.limb != 0) {
            let ahead = c.front - all.z;
            let on = ahead.gt(zero) & own.gt(zero) & !top.eq(F4::all(c.limb as f32));
            if on.any() { dark = on.pick(dark.max((1.0 - smooth4(0.0, CREASE_REACH, c.distances(p))) * smooth4(0.0, 4.0, ahead)), dark); }
        }
    }
    // Nor does it there where the leg is still lit as the torso.
    let root = if FORM { much * torso(&all) } else { zero };
    (all, dark * own * crease * (1.0 - root))
}

/// Premultiplied BGRA, top row first, exactly what Windows wants for a layered window.
pub fn render(scene: &Scene, view: View, px: &mut [u32], w: usize, h: usize) {
    assert_eq!(px.len(), w * h);
    px.fill(0);
    let inv = 1.0 / view.scale;
    let cover = |d: F4| (0.5 - d * view.scale).clamp(0.0, 1.0);
    // One pixel beside a limb it has dropped by a whole blend, which is what keeps inner edges smooth.
    let steep = |l: &Layer| l.blend.max(1.0) * view.scale * 1.2;
    // Further out than this a part leaves nothing on a pixel: no colour, no outline and no shadow.
    let unseen = |l: &Layer| (scene.outline + inv).max(if l.contact > 0.0 { CONTACT_REACH + 5.0 } else { 0.0 });
    let unit = |x: f32, y: f32| v2(x * inv - view.origin.x, (h as f32 - y) * inv - view.origin.y);

    let (mut cones, mut eggs, mut marks): (Vec<Ready>, Vec<Egg>, Vec<Mark>) = (vec![], vec![], vec![]);
    let mut layers: Vec<Layer> = Vec::with_capacity(scene.parts.len());
    for p in &scene.parts {
        let from = (cones.len(), eggs.len(), marks.len());
        let much = p.form.map_or(0.0, |f| f.much);
        for (i, l) in p.limbs.iter().enumerate() {
            let past = |on: (f32, f32), k: usize| smooth(on.0, on.1, k as f32 / l.cones.len() as f32);
            let own = |k: usize| 1.0 - much * (1.0 - past(l.own, k));
            let tag = |k: usize| if l.tag { 1.0 } else { past(l.trunk, k) - 1.0 };
            cones.extend(l.cones.iter().enumerate().filter(|(_, c)| c.ra.max(c.rb) > 0.5).map(|(k, c)| Ready::new(c, i as u32, (tag(k), tag(k + 1)), (own(k), own(k + 1)))));
        }
        eggs.extend(p.paints.iter().map(Egg::new));
        marks.extend(p.decals.iter().filter_map(Mark::new));
        let middle = cones[from.0..].iter().max_by(|a, b| a.ra.total_cmp(&b.ra)).map_or(0.0, |c| c.za);
        let low = cones[from.0..].iter().filter(|c| c.limb == 0).fold(f32::MAX, |z, c| z.min(c.za).min(c.zb));
        layers.push(Layer { middle, low, cones: (from.0, cones.len()), eggs: (from.1, eggs.len()), marks: (from.2, marks.len()), blend: p.blend, crease: p.crease, contact: p.contact, form: p.form.as_ref().map(Plain::new), fades: if p.limbs.iter().any(|l| l.fade.is_some()) { p.limbs.iter().map(|l| l.fade).collect() } else { vec![] }, fuzz: p.fuzz, trunk: p.limbs.first().is_some_and(|l| l.trunk == ALL), joint: p.joint, light: p.light });
    }
    let outline = floats(scene.outline_color).map(F4::all);
    let (mut near, mut eggs_near, mut on_marks): (Vec<Ready>, Vec<usize>, Vec<usize>) = (Vec::with_capacity(cones.len()), vec![], vec![]);
    let mut depth = vec![F4::all(0.0); layers.len()];
    let mut here: Vec<Near> = Vec::with_capacity(layers.len());

    for ty in (0..h).step_by(TILE) { for tx in (0..w).step_by(TILE) {
        let (x1, y1) = ((tx + TILE).min(w), (ty + TILE).min(h));
        let mid = unit((tx + x1) as f32 / 2.0, (ty + y1) as f32 / 2.0);
        let half = TILE as f32 * 0.7072 * inv + inv;
        near.clear(); eggs_near.clear(); on_marks.clear(); here.clear();
        for (i, l) in layers.iter().enumerate() {
            let reach = half + scene.outline.max(if l.contact > 0.0 { CONTACT_REACH + 5.0 } else { 0.0 }) + l.blend;
            let from = (near.len(), eggs_near.len(), on_marks.len());
            // Where the core fills the whole tile it comes at least up to `floor`.
            let (safe, mut floor) = (half + inv + l.fuzz.map_or(0.0, |f| f.deep), f32::MIN);
            near.extend(cones[l.cones.0..l.cones.1].iter().filter_map(|c| {
                let d = c.distance(mid);
                // What stands out far in front of the core takes longer to fall away behind it.
                if d >= reach && d >= half + (c.front - floor.max(l.low) + l.blend) / steep(l) { return None; }
                // That deep inside the outline of a ball its surface is this high.
                let high = |deep: f32, r: f32| { let deep = deep.clamp(0.0, r); (deep * (2.0 * r - deep)).sqrt() };
                if c.limb == 0 && d < -safe { floor = floor.max(c.za.min(c.zb) + high(-half - d, c.ra.min(c.rb))); }
                Some(Ready { near: c.za.max(c.zb) + high(half - d, c.ra.max(c.rb)) + 0.01, ..*c })
            }));
            if floor > f32::MIN {
                // What lies so far behind it that nothing of it can show is not worth a look, nor can it colour what shows a little.
                let k = l.blend.max(0.01);
                let fold = 2.0 * (k.min(l.joint) + l.light);
                let (mut to, mut at) = (from.0, from.0);
                while at < near.len() {
                    let limb = near[at].limb;
                    let end = at + near[at..].iter().take_while(|c| c.limb == limb).count();
                    let hidden = limb != 0 && near[at..end].iter().all(|c| c.near < floor - k - fold && (l.crease <= 0.0 || c.front <= floor));
                    for i in at..end { if !hidden && (limb != 0 || near[i].near >= floor - fold) { near[to] = near[i]; to += 1; } }
                    at = end;
                }
                near.truncate(to);
            }
            if near.len() == from.0 { continue; }
            eggs_near.extend((l.eggs.0..l.eggs.1).filter(|&m| (v2(eggs[m].at.x, eggs[m].at.y) - mid).len() < eggs[m].reach + half));
            let front = near[from.0..].iter().fold(f32::MIN, |z, c| z.max(c.front)) + l.blend;
            on_marks.extend((l.marks.0..l.marks.1).filter(|&m| (marks[m].at - mid).len() < marks[m].reach + half));
            here.push(Near { layer: i, cones: (from.0, near.len()), eggs: (from.1, eggs_near.len()), marks: (from.2, on_marks.len()), front });
        }
        let shade_here = scene.shadows.iter().any(|s| (s.at.x - mid.x).abs() < s.rx + half && (s.at.y - mid.y).abs() < s.ry + half);
        if here.is_empty() && !shade_here { continue; }

        // Four pixels at a time. On the right edge the last ones may lie outside the picture; those are not kept.
        for y in ty..y1 { for x in (tx..x1).step_by(4) {
            let corner = unit(x as f32, y as f32 + 0.5);
            let p = P4 { x: F4::of([0.5, 1.5, 2.5, 3.5].map(|i| (x as f32 + i) * inv - view.origin.x)), y: F4::all(corner.y) };
            let (zero, one, least, most) = (F4::all(0.0), F4::all(1.0), F4::all(f32::MIN), F4::all(f32::MAX));
            let (mut c, mut solid, mut nearest) = ([zero; 3], zero, most);
            // The last part that fills this pixel hides every earlier one that cannot reach in front of it.
            let (mut wall, mut kept, mut kept_by) = (least, None::<(Hit, F4)>, F4::all(-1.0));
            for (n, e) in here.iter().enumerate().rev() {
                let (l, cones) = (&layers[e.layer], &near[e.cones.0..e.cones.1]);
                let hidden = F4::all(e.front).lt(wall);
                if hidden.every() { depth[n] = most; continue; }
                let d = match l.fuzz {
                    None => field(cones, l.blend, p, -inv),
                    Some(f) => {
                        let d = field(cones, l.blend, p, -inv - f.deep);
                        let edge = (d.gt(F4::all(-inv - f.deep)) & d.lt(F4::all(unseen(l)))).bits();
                        if edge == 0 { d } else { let v = d.get(); F4::of(std::array::from_fn(|i| if edge >> i & 1 == 1 { v[i] + gap(p.at(i), f) } else { v[i] })) }
                    }
                };
                depth[n] = hidden.pick(most, d);
                nearest = nearest.min(depth[n]);
                let full = wall.eq(least) & cover(depth[n]).ge(one);
                if full.any() {
                    let hit = surface(cones, l, p, steep(l), view.scale);
                    (wall, kept_by) = (full.pick(hit.0.z, wall), full.pick(F4::all(n as f32), kept_by));
                    kept = Some(match kept { Some(k) => (Hit::pick(full, hit.0, k.0), full.pick(hit.1, k.1)), None => hit });
                }
            }
            let mut below = least;
            for (n, e) in here.iter().enumerate() {
                let (l, d, cones) = (&layers[e.layer], depth[n], &near[e.cones.0..e.cones.1]);
                let a = cover(d);
                if l.contact > 0.0 {
                    let on = solid.gt(zero) & a.lt(one) & d.lt(F4::all(CONTACT_REACH + 5.0));
                    if on.any() {
                        let q = P4 { x: p.x + CONTACT_FALL.x, y: p.y + CONTACT_FALL.y };
                        let t = (1.0 - smooth4(-1.0, CONTACT_REACH, field(cones, l.blend, q, -1.0))) * l.contact * (1.0 - smooth4(2.0, 10.0, below - l.middle)); // only on what lies behind
                        for i in 0..3 { c[i] = on.pick(c[i] * (1.0 - (1.0 - SHADE[i] * SHADE[i]) * t), c[i]); }
                    }
                }
                let on = a.gt(zero);
                if !on.any() { continue; }
                let mine = kept_by.eq(F4::all(n as f32));
                let (hit, crease) = match kept {
                    Some(k) if (mine | !on).every() => k,
                    Some(k) if mine.any() => { let h = surface(cones, l, p, steep(l), view.scale); (Hit::pick(mine, k.0, h.0), mine.pick(k.1, h.1)) }
                    _ => surface(cones, l, p, steep(l), view.scale),
                };
                let mut f = [hit.c[0], hit.c[1], hit.c[2]];
                let spot = N4::new(p.x, p.y, hit.z);
                for &m in &eggs_near[e.eggs.0..e.eggs.1] {
                    let egg = &eggs[m];
                    let may = if egg.tagged { hit.c[3].max(zero) } else if egg.trunk { torso(&hit) } else { one };
                    if !(may.gt(zero) & on).any() { continue; }
                    tint(&mut f, egg.color.map(F4::all), egg.cover(spot, view.scale) * egg.alpha * may);
                }
                let lit = hit.n.along(LIGHT) / hit.n.len().max(F4::all(0.2));
                let t = (1.0 - smooth4(-0.5, 0.42, lit)) * (1.0 - 0.75 * hit.c[3].max(zero)); // ears are thin and let light through
                for i in 0..3 { f[i] = f[i] * ((1.0 - (1.0 - SHADE[i]) * t) * (1.0 - (1.0 - SHADE[i] * SHADE[i]) * crease)); }
                for &m in &on_marks[e.marks.0..e.marks.1] {
                    // On a body that is one with its head they stay off a leg in front of the face.
                    let t = cover(marks[m].distance(p)) * marks[m].alpha * if l.trunk { torso(&hit) } else { one };
                    tint(&mut f, marks[m].color.map(F4::all), t);
                }
                // Keep `c` unpremultiplied: where nothing was painted yet, take the new colour whole.
                let total = a + solid * (1.0 - a);
                let over = below.eq(least).pick(one, ((hit.z - below) / PASS + 1.0).clamp(0.0, 1.0));
                tint(&mut c, f, on.pick(lerp4(a * (1.0 - solid), a, over) / total, zero));
                solid = on.pick(total, solid);
                below = a.gt(F4::all(0.5)).pick(below.max(hit.z), below);
            }
            let rim = if scene.outline > 0.0 { cover(nearest - scene.outline) } else { zero };
            let mut dark = zero;
            if shade_here && rim.max(solid).lt(one).any() {
                for s in &scene.shadows {
                    let (dx, dy) = ((p.x - s.at.x) / s.rx, (p.y - s.at.y) / s.ry);
                    let r = 1.0 - (dx * dx + dy * dy);
                    dark = dark.max(s.alpha * (r.max(zero) * 2.2).min(one));
                }
            }
            // Drawing over outline over shadow (which is black, so it only adds alpha).
            let under = rim * (1.0 - solid);
            let alpha = solid + under + dark * (1.0 - solid) * (1.0 - rim);
            if !alpha.gt(zero).any() { continue; }
            let a = (alpha * 255.0 + 0.5).whole();
            let [r, g, b] = std::array::from_fn(|i| (c[i] * solid + outline[i] * under + 0.5).whole().min(a));
            let four = a.pixels(r, g, b);
            let n = (x1 - x).min(4);
            px[y * w + x..][..n].copy_from_slice(&four[..n]);
        } }
    } }
}

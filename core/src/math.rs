use std::ops::{Add, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V2 { pub x: f32, pub y: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3 { pub x: f32, pub y: f32, pub z: f32 }

pub const fn v2(x: f32, y: f32) -> V2 { V2 { x, y } }
pub const fn v3(x: f32, y: f32, z: f32) -> V3 { V3 { x, y, z } }

impl V2 {
    pub fn dot(self, o: V2) -> f32 { self.x * o.x + self.y * o.y }
    pub fn cross(self, o: V2) -> f32 { self.x * o.y - self.y * o.x }
    pub fn len(self) -> f32 { self.dot(self).sqrt() }
}
impl V3 {
    pub fn dot(self, o: V3) -> f32 { self.x * o.x + self.y * o.y + self.z * o.z }
    pub fn cross(self, o: V3) -> V3 { v3(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x) }
    pub fn len(self) -> f32 { self.dot(self).sqrt() }
    pub fn unit(self) -> V3 { self * (1.0 / self.len().max(1e-6)) }
    /// Turn around z: from forward (x) towards the left (y).
    pub fn yaw(self, a: f32) -> V3 { let (s, c) = a.sin_cos(); v3(self.x * c - self.y * s, self.x * s + self.y * c, self.z) }
    /// Nose up for positive angles.
    pub fn pitch(self, a: f32) -> V3 { let (s, c) = a.sin_cos(); v3(self.x * c - self.z * s, self.y, self.x * s + self.z * c) }
    /// Tilt towards the right for positive angles.
    pub fn roll(self, a: f32) -> V3 { let (s, c) = a.sin_cos(); v3(self.x, self.y * c - self.z * s, self.y * s + self.z * c) }
}
impl Add for V2 { type Output = V2; fn add(self, o: V2) -> V2 { v2(self.x + o.x, self.y + o.y) } }
impl Sub for V2 { type Output = V2; fn sub(self, o: V2) -> V2 { v2(self.x - o.x, self.y - o.y) } }
impl Mul<f32> for V2 { type Output = V2; fn mul(self, k: f32) -> V2 { v2(self.x * k, self.y * k) } }
impl Add for V3 { type Output = V3; fn add(self, o: V3) -> V3 { v3(self.x + o.x, self.y + o.y, self.z + o.z) } }
impl Sub for V3 { type Output = V3; fn sub(self, o: V3) -> V3 { v3(self.x - o.x, self.y - o.y, self.z - o.z) } }
impl Mul<f32> for V3 { type Output = V3; fn mul(self, k: f32) -> V3 { v3(self.x * k, self.y * k, self.z * k) } }
impl Neg for V3 { type Output = V3; fn neg(self) -> V3 { v3(-self.x, -self.y, -self.z) } }

pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn mix(a: V3, b: V3, t: f32) -> V3 { a + (b - a) * t }
/// 0 below `a`, 1 above `b`, smooth between.
pub fn smooth(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }

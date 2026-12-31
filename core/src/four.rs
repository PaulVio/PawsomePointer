//! Four numbers worked out at once: four pixels next to each other, with SSE2, which every 64-bit x86 processor has.
//! Every operation gives the same bits as doing the numbers one by one.
use std::arch::x86_64::*;
use std::ops::{Add, BitAnd, BitOr, Div, Mul, Neg, Not, Sub};
use crate::math::{V2, V3};

#[derive(Clone, Copy)]
pub struct F4(__m128);
/// Yes or no for each of the four.
#[derive(Clone, Copy)]
pub struct B4(__m128);

// SAFETY, for all of these: SSE2 is part of every 64-bit x86 processor, and none of them touches memory other than its own arguments.
impl F4 {
    #[inline(always)]
    pub fn all(v: f32) -> F4 { F4(unsafe { _mm_set1_ps(v) }) }
    #[inline(always)]
    pub fn of(v: [f32; 4]) -> F4 { F4(unsafe { _mm_loadu_ps(v.as_ptr()) }) }
    #[inline(always)]
    pub fn get(self) -> [f32; 4] { let mut v = [0.0; 4]; unsafe { _mm_storeu_ps(v.as_mut_ptr(), self.0) }; v }
    #[inline(always)]
    pub fn min(self, o: F4) -> F4 { F4(unsafe { _mm_min_ps(self.0, o.0) }) }
    #[inline(always)]
    pub fn max(self, o: F4) -> F4 { F4(unsafe { _mm_max_ps(self.0, o.0) }) }
    #[inline(always)]
    pub fn clamp(self, a: f32, b: f32) -> F4 { self.max(F4::all(a)).min(F4::all(b)) }
    #[inline(always)]
    pub fn sqrt(self) -> F4 { F4(unsafe { _mm_sqrt_ps(self.0) }) }
    #[inline(always)]
    pub fn abs(self) -> F4 { F4(unsafe { _mm_andnot_ps(_mm_set1_ps(-0.0), self.0) }) }
    #[inline(always)]
    pub fn lt(self, o: F4) -> B4 { B4(unsafe { _mm_cmplt_ps(self.0, o.0) }) }
    #[inline(always)]
    pub fn le(self, o: F4) -> B4 { B4(unsafe { _mm_cmple_ps(self.0, o.0) }) }
    #[inline(always)]
    pub fn gt(self, o: F4) -> B4 { o.lt(self) }
    #[inline(always)]
    pub fn ge(self, o: F4) -> B4 { o.le(self) }
    #[inline(always)]
    pub fn eq(self, o: F4) -> B4 { B4(unsafe { _mm_cmpeq_ps(self.0, o.0) }) }
    /// As whole numbers without what comes after the point, one byte each, joined to pixels: `self` ends up highest.
    #[inline(always)]
    pub fn pixels(self, r: F4, g: F4, b: F4) -> [u32; 4] {
        let mut v = [0u32; 4];
        unsafe {
            let i = |f: F4| _mm_cvttps_epi32(f.0);
            let px = _mm_or_si128(_mm_or_si128(_mm_slli_epi32(i(self), 24), _mm_slli_epi32(i(r), 16)), _mm_or_si128(_mm_slli_epi32(i(g), 8), i(b)));
            _mm_storeu_si128(v.as_mut_ptr().cast(), px);
        }
        v
    }
    /// The whole part only, for numbers from 0 to 255.
    #[inline(always)]
    pub fn whole(self) -> F4 { F4(unsafe { _mm_cvtepi32_ps(_mm_cvttps_epi32(self.0)) }) }
}
impl B4 {
    pub const NO: B4 = B4(unsafe { std::mem::transmute::<[u32; 4], __m128>([0; 4]) });
    pub const YES: B4 = B4(unsafe { std::mem::transmute::<[u32; 4], __m128>([u32::MAX; 4]) });
    #[inline(always)]
    pub fn pick(self, yes: F4, no: F4) -> F4 { F4(unsafe { _mm_or_ps(_mm_and_ps(self.0, yes.0), _mm_andnot_ps(self.0, no.0)) }) }
    /// One bit each, the first the lowest.
    #[inline(always)]
    pub fn bits(self) -> i32 { unsafe { _mm_movemask_ps(self.0) } }
    #[inline(always)]
    pub fn any(self) -> bool { self.bits() != 0 }
    #[inline(always)]
    pub fn every(self) -> bool { self.bits() == 15 }
}
macro_rules! op { ($($t:ident $f:ident $i:ident),*) => { $(
    impl $t for F4 { type Output = F4; #[inline(always)] fn $f(self, o: F4) -> F4 { F4(unsafe { $i(self.0, o.0) }) } }
    impl $t<f32> for F4 { type Output = F4; #[inline(always)] fn $f(self, o: f32) -> F4 { $t::$f(self, F4::all(o)) } }
    impl $t<F4> for f32 { type Output = F4; #[inline(always)] fn $f(self, o: F4) -> F4 { $t::$f(F4::all(self), o) } }
)* } }
op!(Add add _mm_add_ps, Sub sub _mm_sub_ps, Mul mul _mm_mul_ps, Div div _mm_div_ps);
impl Neg for F4 { type Output = F4; #[inline(always)] fn neg(self) -> F4 { F4(unsafe { _mm_xor_ps(self.0, _mm_set1_ps(-0.0)) }) } }
impl BitAnd for B4 { type Output = B4; #[inline(always)] fn bitand(self, o: B4) -> B4 { B4(unsafe { _mm_and_ps(self.0, o.0) }) } }
impl BitOr for B4 { type Output = B4; #[inline(always)] fn bitor(self, o: B4) -> B4 { B4(unsafe { _mm_or_ps(self.0, o.0) }) } }
impl Not for B4 { type Output = B4; #[inline(always)] fn not(self) -> B4 { B4(unsafe { _mm_xor_ps(self.0, B4::YES.0) }) } }

/// Four spots of the picture, and four of the room.
#[derive(Clone, Copy)]
pub struct P4 { pub x: F4, pub y: F4 }
#[derive(Clone, Copy)]
pub struct N4 { pub x: F4, pub y: F4, pub z: F4 }
impl P4 {
    #[inline(always)]
    pub fn from(self, o: V2) -> P4 { P4 { x: self.x - o.x, y: self.y - o.y } }
    /// `o.dot(self)` and `o.cross(self)` as `V2` has them.
    #[inline(always)]
    pub fn along(self, o: V2) -> F4 { o.x * self.x + o.y * self.y }
    #[inline(always)]
    pub fn across(self, o: V2) -> F4 { o.x * self.y - o.y * self.x }
    #[inline(always)]
    pub fn square(self) -> F4 { self.x * self.x + self.y * self.y }
    #[inline(always)]
    pub fn at(self, i: usize) -> V2 { V2 { x: self.x.get()[i], y: self.y.get()[i] } }
}
impl N4 {
    #[inline(always)]
    pub fn new(x: F4, y: F4, z: F4) -> N4 { N4 { x, y, z } }
    #[inline(always)]
    pub fn from(self, o: V3) -> N4 { N4 { x: self.x - o.x, y: self.y - o.y, z: self.z - o.z } }
    #[inline(always)]
    pub fn along(self, o: V3) -> F4 { o.x * self.x + o.y * self.y + o.z * self.z }
    #[inline(always)]
    pub fn len(self) -> F4 { (self.x * self.x + self.y * self.y + self.z * self.z).sqrt() }
    #[inline(always)]
    pub fn times(self, k: F4) -> N4 { N4 { x: self.x * k, y: self.y * k, z: self.z * k } }
    #[inline(always)]
    pub fn to(self, o: N4, t: F4) -> N4 { N4 { x: lerp4(self.x, o.x, t), y: lerp4(self.y, o.y, t), z: lerp4(self.z, o.z, t) } }
    #[inline(always)]
    pub fn pick(on: B4, a: N4, b: N4) -> N4 { N4 { x: on.pick(a.x, b.x), y: on.pick(a.y, b.y), z: on.pick(a.z, b.z) } }
}
#[inline(always)]
pub fn lerp4(a: F4, b: F4, t: F4) -> F4 { a + (b - a) * t }
#[inline(always)]
pub fn smooth4(a: f32, b: f32, x: F4) -> F4 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::{lerp, smooth};

    /// Whatever is worked out for four at once comes out as it does one by one, to the last bit.
    #[test]
    fn four_at_once_are_the_same_as_one_by_one() {
        let v: Vec<f32> = (0..400).map(|i| ((i * 7919) % 1009) as f32 * 0.037 - 17.3).chain([0.0, 1.0, -1.0, 255.0]).collect();
        for (&a, &b) in v.as_chunks::<4>().0.iter().zip(v[4..].as_chunks::<4>().0) {
            let (x, y) = (F4::of(a), F4::of(b));
            let same = |four: F4, one: &dyn Fn(f32, f32) -> f32| for i in 0..4 { assert_eq!(four.get()[i].to_bits(), one(a[i], b[i]).to_bits(), "{} {}", a[i], b[i]); };
            same(x + y * 2.5 - x / 3.0, &|x, y| x + y * 2.5 - x / 3.0);
            same(x.min(y).abs().sqrt() - x.max(y), &|x, y| x.min(y).abs().sqrt() - x.max(y));
            same(-x.clamp(-2.0, 9.0), &|x, _| -x.clamp(-2.0, 9.0));
            same(lerp4(x, y, smooth4(-5.0, 11.0, x)), &|x, y| lerp(x, y, smooth(-5.0, 11.0, x)));
            same((x.lt(y) & !y.gt(F4::all(9.0)) | x.ge(F4::all(15.0))).pick(x, y), &|x, y| if x < y && y <= 9.0 || x >= 15.0 { x } else { y });
            same(x.abs().whole(), &|x, _| x.abs() as u8 as f32);
        }
    }
    #[test]
    fn the_four_parts_of_a_pixel_land_in_their_places() {
        assert_eq!(F4::all(255.0).pixels(F4::all(1.0), F4::all(2.0), F4::of([0.0, 3.0, 4.0, 5.0])), [0xFF010200, 0xFF010203, 0xFF010204, 0xFF010205]);
    }
}

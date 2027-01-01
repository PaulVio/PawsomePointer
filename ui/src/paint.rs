//! Puts shapes, pictures and words into an opaque picture, with soft edges.
use crate::control::{rect, Rect};
use crate::path::Path;
use paw_core::math::{v2, V2};

/// Alpha, red, green, blue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ink(pub u32);
impl Ink {
    fn parts(self) -> [f32; 4] { [24, 16, 8, 0].map(|k| (self.0 >> k & 255) as f32) }
    /// As much of `o` as `t` says, 0 to 1.
    pub fn mix(self, o: Ink, t: f32) -> Ink {
        let (a, b) = (self.parts(), o.parts());
        Ink((0..4).fold(0, |v, i| v << 8 | (a[i] + (b[i] - a[i]) * t).round() as u32))
    }
    pub fn clear(self, alpha: f32) -> Ink { Ink(self.0 & 0xFF_FFFF | (((self.0 >> 24) as f32 * alpha).round() as u32) << 24) }
}

/// A picture with premultiplied pixels, the top row first. `foot` is the spot in it that is put where the picture is wanted.
#[derive(Clone, Debug, Default)]
pub struct Sprite { pub px: Vec<u32>, pub w: usize, pub h: usize, pub foot: (i32, i32) }

pub struct Canvas<'a> { px: &'a mut [u32], w: usize, h: usize, zoom: f32,
    /// Left, top, right, bottom in pixels. Nothing outside is touched.
    clip: [i32; 4], cover: Vec<f32> }

impl<'a> Canvas<'a> {
    /// `only`: the part that is to be drawn.
    pub fn new(px: &'a mut [u32], w: usize, h: usize, zoom: f32, only: Rect) -> Canvas<'a> {
        assert_eq!(px.len(), w * h);
        let mut c = Canvas { px, w, h, zoom, clip: [0, 0, w as i32, h as i32], cover: vec![] };
        c.clip = c.pixels(only);
        c
    }
    pub fn zoom(&self) -> f32 { self.zoom }
    /// The pixels that a part touches, as far as there are any.
    pub fn pixels(&self, r: Rect) -> [i32; 4] {
        let z = self.zoom;
        [((r.x * z).floor() as i32).clamp(0, self.w as i32), ((r.y * z).floor() as i32).clamp(0, self.h as i32), ((r.right() * z).ceil() as i32).clamp(0, self.w as i32), ((r.bottom() * z).ceil() as i32).clamp(0, self.h as i32)]
    }
    /// Whether anything of it would be seen.
    pub fn sees(&self, r: Rect) -> bool { let p = self.pixels(r); p[0].max(self.clip[0]) < p[2].min(self.clip[2]) && p[1].max(self.clip[1]) < p[3].min(self.clip[3]) }
    /// Draws into a part only.
    pub fn within(&mut self, r: Rect, draw: impl FnOnce(&mut Self)) {
        let (old, p) = (self.clip, self.pixels(r));
        self.clip = [old[0].max(p[0]), old[1].max(p[1]), old[2].min(p[2]), old[3].min(p[3])];
        if self.clip[0] < self.clip[2] && self.clip[1] < self.clip[3] { draw(self); }
        self.clip = old;
    }

    #[inline]
    fn blend(to: &mut u32, [_, r, g, b]: [f32; 4], a: f32) {
        let f = |k: u32, v: f32| { let old = (*to >> k & 255) as f32; (old + (v - old) * a + 0.5) as u32 };
        *to = 0xFF00_0000 | f(16, r) << 16 | f(8, g) << 8 | f(0, b);
    }

    /// The box of `p` in pixels with a margin of `more` around it, cut to what may be drawn from top to bottom and, if `both`, to the sides.
    fn area(&self, p: &Path, more: f32, both: bool) -> Option<[i32; 4]> {
        let (lo, hi) = p.bounds();
        let z = self.zoom;
        let mut a = [(lo.x * z - more).floor() as i32, (lo.y * z - more).floor() as i32, (hi.x * z + more).ceil() as i32, (hi.y * z + more).ceil() as i32];
        if a[0] >= self.clip[2] || a[2] <= self.clip[0] { return None; }
        if both { (a[0], a[2]) = (a[0].max(self.clip[0]), a[2].min(self.clip[2])); }
        (a[1], a[3]) = (a[1].max(self.clip[1]), a[3].min(self.clip[3]));
        (a[0] < a[2] && a[1] < a[3]).then_some(a)
    }

    pub fn fill(&mut self, p: &Path, ink: Ink) {
        let Some(a) = self.area(p, 0.0, false) else { return };
        let (w, h) = ((a[2] - a[0]) as usize + 2, (a[3] - a[1]) as usize);
        self.cover.clear();
        self.cover.resize(w * h, 0.0);
        let off = v2(a[0] as f32, a[1] as f32);
        for (l, _) in &p.lines { for i in 0..l.len() { edge(&mut self.cover, w, h, l[i] * self.zoom - off, l[(i + 1) % l.len()] * self.zoom - off); } }
        let parts = ink.parts();
        for y in 0..h {
            let mut sum = 0.0;
            for x in 0..w - 2 {
                sum += self.cover[y * w + x];
                let (c, at) = (sum.abs().min(1.0), a[0] + x as i32);
                if c > 0.002 && at >= self.clip[0] && at < self.clip[2] { Self::blend(&mut self.px[(a[1] as usize + y) * self.w + at as usize], parts, c * parts[0] / 255.0); }
            }
        }
    }
    pub fn round(&mut self, r: Rect, radius: f32, ink: Ink) { self.fill(&Path::round(r, radius), ink); }

    /// A line along the path with round ends.
    pub fn line(&mut self, p: &Path, wide: f32, ink: Ink) {
        let (half, z) = (wide * 0.5 * self.zoom, self.zoom);
        let Some(a) = self.area(p, half + 1.0, true) else { return };
        let (w, h) = ((a[2] - a[0]) as usize, (a[3] - a[1]) as usize);
        self.cover.clear();
        self.cover.resize(w * h, 0.0);
        let off = v2(a[0] as f32 + -0.5, a[1] as f32 - 0.5); // from the middles of the pixels
        for (l, closed) in &p.lines {
            let n = l.len();
            for i in 0..if *closed { n } else { n.saturating_sub(1).max(1) } {
                let (s, e) = (l[i] * z - off - v2(1.0, 1.0), l[(i + 1) % n] * z - off - v2(1.0, 1.0));
                let (d, reach) = (e - s, half + 1.0);
                let long = d.dot(d).max(1e-9);
                let span = |a: f32, b: f32, end: usize| ((a.min(b) - reach).floor().max(0.0) as usize, ((a.max(b) + reach).ceil() + 1.0).clamp(0.0, end as f32) as usize);
                let ((x0, x1), (y0, y1)) = (span(s.x, e.x, w), span(s.y, e.y, h));
                for y in y0..y1 { for x in x0..x1 {
                    let q = v2(x as f32, y as f32) - s;
                    let c = (half + 0.5 - (q - d * (q.dot(d) / long).clamp(0.0, 1.0)).len()).clamp(0.0, 1.0);
                    let to = &mut self.cover[y * w + x];
                    *to = to.max(c);
                } }
            }
        }
        let parts = ink.parts();
        // Thinner than a pixel it is fainter instead.
        let most = (half * 2.0).min(1.0) * parts[0] / 255.0;
        for y in 0..h { for x in 0..w {
            let c = self.cover[y * w + x];
            if c > 0.002 { Self::blend(&mut self.px[(a[1] as usize + y) * self.w + a[0] as usize + x], parts, c * most); }
        } }
    }
    /// A line just inside the edge of a round box.
    pub fn ring(&mut self, r: Rect, radius: f32, wide: f32, ink: Ink) { self.line(&Path::round(r.grow(-wide / 2.0), radius - wide / 2.0), wide, ink); }

    /// A picture with its foot at `x`, `y`.
    pub fn picture(&mut self, s: &Sprite, x: f32, y: f32) {
        let (x0, y0) = ((x * self.zoom).round() as i32 - s.foot.0, (y * self.zoom).round() as i32 - s.foot.1);
        for y in y0.max(self.clip[1])..(y0 + s.h as i32).min(self.clip[3]) {
            let (from, to) = (x0.max(self.clip[0]), (x0 + s.w as i32).min(self.clip[2]));
            if from >= to { return; }
            let row = &s.px[((y - y0) as usize * s.w + (from - x0) as usize)..][..(to - from) as usize];
            for (d, &p) in self.px[y as usize * self.w + from as usize..].iter_mut().zip(row) {
                match p >> 24 {
                    0 => {}
                    255 => *d = p,
                    a => {
                        let k = 255 - a;
                        let f = |s: u32| ((*d >> s & 255) * k + 127) / 255 + (p >> s & 255);
                        *d = 0xFF00_0000 | f(16).min(255) << 16 | f(8).min(255) << 8 | f(0).min(255);
                    }
                }
            }
        }
    }
    /// Words as Windows draws them: how much of the ink each of the three colours of a pixel gets.
    pub(crate) fn cover(&mut self, x0: i32, y0: i32, w: usize, cover: &[[u8; 3]], ink: Ink) {
        let [a, r, g, b] = ink.parts();
        for (i, c) in cover.iter().enumerate().filter(|(_, c)| **c != [0; 3]) {
            let (x, y) = (x0 + (i % w) as i32, y0 + (i / w) as i32);
            if x < self.clip[0] || y < self.clip[1] || x >= self.clip[2] || y >= self.clip[3] { continue; }
            let to = &mut self.px[y as usize * self.w + x as usize];
            let f = |k: u32, v: f32, c: u8| { let old = (*to >> k & 255) as f32; (old + (v - old) * (c as f32 / 255.0) * a / 255.0 + 0.5) as u32 };
            *to = 0xFF00_0000 | f(16, r, c[0]) << 16 | f(8, g, c[1]) << 8 | f(0, b, c[2]);
        }
    }
    /// Lets what is there go over into `ink` towards the left or right edge of `r`.
    pub fn fade(&mut self, r: Rect, ink: Ink, to_right: bool) {
        let (p, parts) = (self.pixels(r), ink.parts());
        let (x0, wide) = (r.x * self.zoom, r.w * self.zoom);
        for x in p[0].max(self.clip[0])..p[2].min(self.clip[2]) {
            let t = ((x as f32 + 0.5 - x0) / wide).clamp(0.0, 1.0);
            for y in p[1].max(self.clip[1])..p[3].min(self.clip[3]) { Self::blend(&mut self.px[y as usize * self.w + x as usize], parts, if to_right { t } else { 1.0 - t }); }
        }
    }
    pub fn all(&self) -> Rect { rect(0.0, 0.0, self.w as f32 / self.zoom, self.h as f32 / self.zoom) }
}

/// Adds the edge from `a` to `b` to a table in which the sum from the left gives how much of a pixel is inside.
fn edge(table: &mut [f32], w: usize, h: usize, a: V2, b: V2) {
    if a.y == b.y { return; }
    let (way, a, b) = if a.y < b.y { (1.0, a, b) } else { (-1.0, b, a) };
    let slope = (b.x - a.x) / (b.y - a.y);
    let mut x = if a.y < 0.0 { a.x - a.y * slope } else { a.x };
    for y in a.y.max(0.0) as usize..(b.y.ceil().max(0.0) as usize).min(h) {
        let high = ((y + 1) as f32).min(b.y) - (y as f32).max(a.y);
        let (next, d) = (x + slope * high, high * way);
        let (l, r) = if x < next { (x, next) } else { (next, x) };
        let (l, r) = (l.max(0.0), r.max(0.0));
        let (first, last) = (l as usize, r.ceil() as usize);
        let row = &mut table[y * w..(y + 1) * w];
        if last <= first + 1 {
            let part = 0.5 * (l + r) - first as f32;
            row[first] += d * (1.0 - part);
            row[(first + 1).min(w - 1)] += d * part;
        } else {
            let s = 1.0 / (r - l);
            // What the edge leaves free to its right, pixel by pixel.
            let inside = |x: f32| { let t = (x - l).clamp(0.0, r - l); (0.5 * t * t + (x - r).max(0.0) * (r - l)) * s };
            let mut before = 0.0;
            let mut sum = 0.0;
            for (i, cell) in row.iter_mut().enumerate().take(last + 1).skip(first) {
                let upto = inside((i + 1) as f32);
                let here = upto - before;
                *cell += d * (here - sum);
                (before, sum) = (upto, here);
            }
        }
        x = next;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const BLACK: u32 = 0xFF00_0000;
    /// Draws in white on black and gives back the sum of light in points, and the picture.
    fn light(zoom: f32, only: Rect, draw: impl FnOnce(&mut Canvas)) -> (f32, Vec<u32>, usize) {
        let n = (60.0 * zoom) as usize;
        let mut px = vec![BLACK; n * n];
        draw(&mut Canvas::new(&mut px, n, n, zoom, only));
        (px.iter().map(|p| (p & 255) as f32 / 255.0).sum::<f32>() / zoom / zoom, px, n)
    }
    const ALL: Rect = rect(0.0, 0.0, 60.0, 60.0);
    const WHITE: Ink = Ink(0xFFFF_FFFF);
    #[test]
    fn shapes_cover_their_area_at_every_zoom() {
        for z in [1.0, 1.25, 1.5, 2.0] {
            let circle = light(z, ALL, |c| c.fill(&Path::circle(30.3, 29.6, 20.0), WHITE)).0;
            assert!((circle / (std::f32::consts::PI * 400.0) - 1.0).abs() < 0.01, "{z}: {circle}");
            let flat = light(z, ALL, |c| c.round(rect(3.25, 7.5, 40.5, 11.25), 0.0, WHITE)).0;
            assert!((flat / 455.6 - 1.0).abs() < 0.01, "{z}: {flat}");
            let slim = light(z, ALL, |c| c.fill(&Path::svg("M5 5 L55 12 L10 14 z"), WHITE)).0;
            assert!((slim / 207.5 - 1.0).abs() < 0.02, "{z}: {slim}");
        }
    }
    #[test]
    fn a_line_is_as_wide_as_asked_and_has_round_ends() {
        for z in [1.0, 1.5, 2.0] {
            let sum = light(z, ALL, |c| c.line(&Path::svg("M10.5 20.5 H50.5"), 4.0, WHITE)).0;
            assert!((sum / (160.0 + std::f32::consts::PI * 4.0) - 1.0).abs() < 0.03, "{z}: {sum}");
        }
    }
    #[test]
    fn a_line_lies_where_a_shape_of_the_same_size_does() {
        let (_, a, n) = light(2.0, ALL, |c| c.line(&Path::svg("M10 20 H50"), 6.0, WHITE));
        let (_, b, _) = light(2.0, ALL, |c| c.round(rect(7.0, 17.0, 46.0, 6.0), 3.0, WHITE));
        let worst = (0..n * n).map(|i| (a[i] & 255).abs_diff(b[i] & 255)).max().unwrap();
        assert!(worst < 50, "{worst}");
    }
    #[test]
    fn nothing_is_drawn_outside_of_the_part_and_inside_it_is_the_same() {
        let all = |c: &mut Canvas| { c.fill(&Path::circle(30.0, 30.0, 25.0), Ink(0x80FF_FFFF)); c.line(&Path::svg("M0 0 L60 55"), 3.0, WHITE); c.fade(rect(20.0, 0.0, 20.0, 60.0), Ink(BLACK), true); };
        let part = rect(13.0, 21.0, 22.0, 17.0);
        let ((_, whole, n), (_, some, _)) = (light(1.0, ALL, all), light(1.0, part, all));
        for i in 0..n * n {
            let inside = part.has((i % n) as f32, (i / n) as f32);
            assert_eq!(some[i], if inside { whole[i] } else { BLACK }, "{} {}", i % n, i / n);
        }
    }
    #[test]
    fn a_picture_lands_on_its_foot_and_may_hang_over_the_edge() {
        let s = Sprite { px: vec![0xFFFF_FFFF, 0, 0x8080_8080, 0xFFFF_FFFF], w: 2, h: 2, foot: (1, 2) };
        let (_, px, n) = light(1.0, ALL, |c| { c.picture(&s, 10.0, 10.0); c.picture(&s, 0.0, 1.0); c.picture(&s, 60.0, 60.0); });
        assert_eq!((px[8 * n + 9] & 255, px[8 * n + 10] & 255, px[9 * n + 9] & 255, px[9 * n + 10] & 255), (255, 0, 128, 255));
        assert_eq!(px[0] & 255, 255, "the half that is still inside");
    }
    #[test]
    fn inks_mix() { assert_eq!((Ink(0xFF000000).mix(Ink(0xFFFF8000), 0.5), WHITE.clear(0.5)), (Ink(0xFF804000), Ink(0x80FF_FFFF))); }
}

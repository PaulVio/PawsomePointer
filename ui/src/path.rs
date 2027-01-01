//! Outlines, written the way SVG writes them.
use crate::control::Rect;
use paw_core::math::{v2, V2};
use std::f32::consts::TAU;

/// Rows of points. `true` means that the last one is joined to the first.
#[derive(Clone, Debug, Default)]
pub struct Path { pub lines: Vec<(Vec<V2>, bool)> }

/// Points on a bent line, and the angle between two points on an arc.
const STEPS: usize = 14;
const TURN: f32 = 0.07;

impl Path {
    /// Knows M L H V Q C A Z and their small forms. The texts are all in this program, so a mistake in one is a mistake of ours.
    pub fn svg(d: &str) -> Path {
        let mut parts = vec![];
        let mut number = String::new();
        let flush = |n: &mut String, p: &mut Vec<Result<char, f32>>| if !n.is_empty() { p.push(Err(n.parse().expect("a number in a path"))); n.clear(); };
        for ch in d.chars() {
            match ch {
                'a'..='z' | 'A'..='Z' => { flush(&mut number, &mut parts); parts.push(Ok(ch)); }
                '-' if !number.is_empty() => { flush(&mut number, &mut parts); number.push(ch); }
                '.' if number.contains('.') => { flush(&mut number, &mut parts); number.push(ch); }
                '0'..='9' | '.' | '-' => number.push(ch),
                _ => flush(&mut number, &mut parts),
            }
        }
        flush(&mut number, &mut parts);
        let mut out = Path::default();
        let (mut at, mut first, mut what, mut i) = (v2(0.0, 0.0), v2(0.0, 0.0), 'M', 0);
        while i < parts.len() {
            if let Ok(c) = parts[i] { what = c; i += 1; }
            if what.eq_ignore_ascii_case(&'z') { if let Some(l) = out.lines.last_mut() { l.1 = true; } at = first; continue; }
            let mut n = || { let v = parts.get(i).and_then(|p| p.err()).expect("a number in a path"); i += 1; v };
            let from = if what.is_ascii_lowercase() { at } else { v2(0.0, 0.0) };
            match what.to_ascii_uppercase() {
                'M' => { at = from + v2(n(), n()); first = at; out.lines.push((vec![at], false)); what = if what == 'm' { 'l' } else { 'L' }; }
                'L' => { at = from + v2(n(), n()); out.add(first, at); }
                'H' => { at.x = from.x + n(); out.add(first, at); }
                'V' => { at.y = from.y + n(); out.add(first, at); }
                'Q' => { let (a, b, c) = (at, from + v2(n(), n()), from + v2(n(), n())); for k in 1..=STEPS { let t = k as f32 / STEPS as f32; let s = 1.0 - t; out.add(first, a * (s * s) + b * (2.0 * s * t) + c * (t * t)); } at = c; }
                'C' => {
                    let (a, b, c, d) = (at, from + v2(n(), n()), from + v2(n(), n()), from + v2(n(), n()));
                    for k in 1..=STEPS { let t = k as f32 / STEPS as f32; let s = 1.0 - t; out.add(first, a * (s * s * s) + b * (3.0 * s * s * t) + c * (3.0 * s * t * t) + d * (t * t * t)); }
                    at = d;
                }
                'A' => { let (rx, ry, _, large, sweep) = (n(), n(), n(), n() != 0.0, n() != 0.0); let to = from + v2(n(), n()); out.arc(first, at, to, rx, ry, large, sweep); at = to; }
                c => panic!("{c} in a path"),
            }
        }
        out
    }
    fn add(&mut self, first: V2, p: V2) { match self.lines.last_mut() { Some((l, false)) => l.push(p), _ => self.lines.push((vec![first, p], false)) } }
    #[allow(clippy::too_many_arguments)]
    fn arc(&mut self, first: V2, a: V2, b: V2, rx: f32, ry: f32, large: bool, sweep: bool) {
        // On a circle of radius 1 it is only a question of where the middle is.
        let (p, q) = (v2(a.x / rx, a.y / ry), v2(b.x / rx, b.y / ry));
        let half = (q - p) * 0.5;
        let l = half.len().max(1e-6);
        let grow = l.max(1.0); // too small an arc is made to reach
        let off = (grow * grow - l * l).max(0.0).sqrt() * if large == sweep { -1.0 } else { 1.0 };
        let middle = p + half + v2(-half.y, half.x) * (1.0 / l) * off;
        let angle = |v: V2| (v.y - middle.y).atan2(v.x - middle.x);
        let (from, mut by) = (angle(p), angle(q) - angle(p));
        if sweep && by < 0.0 { by += TAU; } else if !sweep && by > 0.0 { by -= TAU; }
        let n = (by.abs() / TURN).ceil().max(1.0) as usize;
        for k in 1..=n { let t = from + by * k as f32 / n as f32; self.add(first, if k == n { b } else { v2((middle.x + grow * t.cos()) * rx, (middle.y + grow * t.sin()) * ry) }); }
    }

    /// A box with round corners.
    pub fn round(r: Rect, radius: f32) -> Path {
        let q = radius.min(r.w / 2.0).min(r.h / 2.0).max(0.0);
        let corners = [(r.right() - q, r.y + q, -0.25), (r.right() - q, r.bottom() - q, 0.0), (r.x + q, r.bottom() - q, 0.25), (r.x + q, r.y + q, 0.5)];
        let n = if q > 0.0 { (TAU / 4.0 / TURN).ceil() as usize } else { 0 };
        let points = corners.iter().flat_map(|&(x, y, turn)| (0..=n).map(move |k| { let a = (turn + 0.25 * k as f32 / n.max(1) as f32) * TAU; v2(x + q * a.cos(), y + q * a.sin()) })).collect();
        Path { lines: vec![(points, true)] }
    }
    pub fn ellipse(x: f32, y: f32, rx: f32, ry: f32) -> Path {
        let n = (TAU / TURN).ceil() as usize;
        Path { lines: vec![((0..n).map(|k| { let a = k as f32 / n as f32 * TAU; v2(x + rx * a.cos(), y + ry * a.sin()) }).collect(), true)] }
    }
    pub fn circle(x: f32, y: f32, r: f32) -> Path { Path::ellipse(x, y, r, r) }

    /// Enlarged, then moved.
    pub fn at(&self, x: f32, y: f32, scale: f32) -> Path { self.each(|p| p * scale + v2(x, y)) }
    pub fn turned(&self, angle: f32) -> Path { let (s, c) = angle.sin_cos(); self.each(|p| v2(p.x * c - p.y * s, p.x * s + p.y * c)) }
    fn each(&self, f: impl Fn(V2) -> V2) -> Path { Path { lines: self.lines.iter().map(|(l, closed)| (l.iter().map(|&p| f(p)).collect(), *closed)).collect() } }
    pub fn and(mut self, o: Path) -> Path { self.lines.extend(o.lines); self }

    /// Cut into pieces `on` long with gaps of `off`.
    pub fn dashed(&self, on: f32, off: f32) -> Path {
        let mut out = Path::default();
        for (l, closed) in &self.lines {
            let (mut left, mut draws) = (on, true);
            let mut now = vec![l[0]];
            for w in l.windows(2).map(|w| (w[0], w[1])).chain(closed.then(|| (l[l.len() - 1], l[0]))) {
                let (mut a, b) = w;
                while (b - a).len() > left {
                    a = a + (b - a) * (left / (b - a).len());
                    if draws { now.push(a); out.lines.push((std::mem::take(&mut now), false)); } else { now = vec![a]; }
                    (draws, left) = (!draws, if draws { off } else { on });
                }
                left -= (b - a).len();
                if draws { now.push(b); }
            }
            if draws && now.len() > 1 { out.lines.push((now, false)); }
        }
        out
    }
    /// The lower and the upper corner.
    pub fn bounds(&self) -> (V2, V2) {
        self.lines.iter().flat_map(|l| &l.0).fold((v2(f32::MAX, f32::MAX), v2(f32::MIN, f32::MIN)), |(a, b), p| (v2(a.x.min(p.x), a.y.min(p.y)), v2(b.x.max(p.x), b.y.max(p.y))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control::rect;
    fn near(a: V2, x: f32, y: f32) -> bool { (a - v2(x, y)).len() < 0.05 }
    #[test]
    fn small_letters_go_on_from_where_it_was() {
        let p = Path::svg("M2 4 L6 8 l4-4 h-2 v1.5 z m1 1 2 2");
        assert_eq!(p.lines.len(), 2);
        let (a, closed) = &p.lines[0];
        assert!(*closed && near(a[2], 10.0, 4.0) && near(a[3], 8.0, 4.0) && near(a[4], 8.0, 5.5));
        assert!(near(p.lines[1].0[0], 3.0, 5.0) && near(p.lines[1].0[1], 5.0, 7.0), "after the end it starts from the first point");
    }
    #[test]
    fn arcs_go_the_way_they_are_told() {
        let (lo, hi) = Path::svg("M0 10 a10 10 0 0 1 20 0").bounds();
        assert!(near(lo, 0.0, 0.0) && near(hi, 20.0, 10.0), "over the top: {lo:?} {hi:?}");
        let (lo, hi) = Path::svg("M0 10 a10 10 0 0 0 20 0").bounds();
        assert!(near(lo, 0.0, 10.0) && near(hi, 20.0, 20.0), "below: {lo:?} {hi:?}");
        let (lo, hi) = Path::svg("M10 0 A10 10 0 1 0 20 10").bounds();
        assert!(near(lo, 0.0, 0.0) && near(hi, 20.0, 20.0), "the long way: {lo:?} {hi:?}");
        let (lo, hi) = Path::svg("M10 0 A10 10 0 0 1 20 10").bounds();
        assert!(near(lo, 10.0, 0.0) && near(hi, 20.0, 10.0), "the short way: {lo:?} {hi:?}");
    }
    #[test]
    fn dashes_cover_their_share() {
        let p = Path::svg("M0 0 H110").dashed(6.0, 5.0);
        let long: f32 = p.lines.iter().map(|l| (l.0[l.0.len() - 1] - l.0[0]).len()).sum();
        assert!(p.lines.len() == 10 && (long - 60.0).abs() < 0.01, "{} {long}", p.lines.len());
    }
    #[test]
    fn a_round_box_stays_in_its_box() {
        let (lo, hi) = Path::round(rect(3.0, 4.0, 20.0, 10.0), 50.0).bounds();
        assert!(near(lo, 3.0, 4.0) && near(hi, 23.0, 14.0));
    }
}

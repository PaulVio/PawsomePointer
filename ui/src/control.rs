//! Places and sums. Nothing here knows of Windows or of pixels.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }
pub const fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect { Rect { x, y, w, h } }
impl Rect {
    pub fn right(&self) -> f32 { self.x + self.w }
    pub fn bottom(&self) -> f32 { self.y + self.h }
    pub fn middle(&self) -> (f32, f32) { (self.x + self.w / 2.0, self.y + self.h / 2.0) }
    pub fn has(&self, x: f32, y: f32) -> bool { x >= self.x && y >= self.y && x < self.right() && y < self.bottom() }
    /// Larger by `d` on every side.
    pub fn grow(&self, d: f32) -> Rect { rect(self.x - d, self.y - d, self.w + 2.0 * d, self.h + 2.0 * d) }
    /// The smallest one around both.
    pub fn with(&self, o: Rect) -> Rect {
        let (x, y) = (self.x.min(o.x), self.y.min(o.y));
        rect(x, y, self.right().max(o.right()) - x, self.bottom().max(o.bottom()) - y)
    }
    /// What both share, possibly nothing.
    pub fn cut(&self, o: Rect) -> Rect {
        let (x, y) = (self.x.max(o.x), self.y.max(o.y));
        rect(x, y, (self.right().min(o.right()) - x).max(0.0), (self.bottom().min(o.bottom()) - y).max(0.0))
    }
}

/// The line the knob of a slider runs on. Values go from 0 to 1, and at the usual one the knob catches a little.
#[derive(Clone, Copy, Debug)]
pub struct Track { pub x: f32, pub w: f32, pub usual: f32 }
const CATCH: f32 = 0.022;
impl Track {
    pub fn at(&self, value: f32) -> f32 { self.x + self.w * value.clamp(0.0, 1.0) }
    pub fn value(&self, x: f32) -> f32 {
        let k = ((x - self.x) / self.w).clamp(0.0, 1.0);
        if (k - self.usual).abs() < CATCH { self.usual } else { k }
    }
}

/// A row that may be longer than what is seen of it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Scroll { pub at: f32, pub all: f32, pub seen: f32 }
/// A thumb any shorter would be hard to catch.
const THUMB: f32 = 48.0;
impl Scroll {
    pub fn most(&self) -> f32 { (self.all - self.seen).max(0.0) }
    pub fn to(&mut self, at: f32) { self.at = at.clamp(0.0, self.most()); }
    /// As little as needed to have `from` to `to` in sight, with some room around it.
    pub fn show(&mut self, from: f32, to: f32, room: f32) {
        let at = self.at.max(to + room - self.seen).min(from - room);
        self.to(at);
    }
    /// Where the thumb starts on a bar as long as what is seen, and how long it is. None if all is in sight.
    pub fn thumb(&self) -> Option<(f32, f32)> {
        if self.most() < 0.5 { return None; }
        let long = (self.seen * self.seen / self.all).max(THUMB).min(self.seen);
        Some((self.at / self.most() * (self.seen - long), long))
    }
    /// The thumb was pulled so that it starts at `x`.
    pub fn pull(&mut self, x: f32) {
        if let Some((_, long)) = self.thumb() { self.to(x / (self.seen - long).max(1.0) * self.most()); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_slider_gives_back_what_it_shows() {
        let t = Track { x: 774.0, w: 164.0, usual: 0.5 };
        for k in [0.0, 0.1, 0.3, 0.5, 0.77, 1.0] { assert!((t.value(t.at(k)) - k).abs() < 1e-4, "{k}"); }
        assert_eq!((t.value(-50.0), t.value(5000.0)), (0.0, 1.0));
    }
    #[test]
    fn a_slider_catches_only_near_its_usual_value() {
        let t = Track { x: 0.0, w: 164.0, usual: 0.5 };
        assert_eq!((t.value(80.0), t.value(84.0)), (0.5, 0.5));
        assert!(t.value(77.0) < 0.48 && t.value(87.0) > 0.52);
    }
    #[test]
    fn a_row_that_fits_has_no_bar_and_does_not_move() {
        let mut s = Scroll { at: 0.0, all: 500.0, seen: 936.0 };
        s.to(300.0);
        assert_eq!((s.at, s.thumb()), (0.0, None));
        s.pull(40.0);
        assert_eq!(s.at, 0.0);
    }
    #[test]
    fn the_bar_reaches_both_ends_and_follows_the_hand() {
        for all in [1100.0, 1300.0, 60_000.0] {
            let mut s = Scroll { at: 0.0, all, seen: 936.0 };
            assert_eq!(s.thumb().unwrap().0, 0.0);
            s.to(1e9);
            let (x, long) = s.thumb().unwrap();
            assert!((x + long - 936.0).abs() < 0.01 && long >= THUMB);
            s.pull(x / 2.0);
            assert!((s.thumb().unwrap().0 - x / 2.0).abs() < 0.01);
        }
    }
    #[test]
    fn what_is_chosen_comes_into_sight_and_nothing_moves_needlessly() {
        let mut s = Scroll { at: 100.0, all: 2000.0, seen: 900.0 };
        s.show(300.0, 380.0, 40.0);
        assert_eq!(s.at, 100.0);
        s.show(1500.0, 1580.0, 40.0);
        assert_eq!(s.at, 720.0);
        s.show(0.0, 80.0, 40.0);
        assert_eq!(s.at, 0.0);
        s.show(1920.0, 2000.0, 40.0);
        assert_eq!(s.at, 1100.0);
    }
    #[test]
    fn rects_join_and_cut() {
        let (a, b) = (rect(0.0, 0.0, 10.0, 10.0), rect(5.0, 8.0, 10.0, 10.0));
        assert_eq!((a.with(b), a.cut(b)), (rect(0.0, 0.0, 15.0, 18.0), rect(5.0, 8.0, 5.0, 2.0)));
        assert_eq!(a.cut(rect(50.0, 50.0, 1.0, 1.0)).w, 0.0);
        assert!(a.has(0.0, 9.9) && !a.has(10.0, 5.0));
    }
}

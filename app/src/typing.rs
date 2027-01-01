//! Whether somebody is typing. It only sees that there was input that is not the mouse, never which key.

/// The pointer has to lie still for this long before other input counts, and it takes more than one: a key goes down and comes up.
const STILL: f64 = 0.5;
const KEYS: u32 = 2;
/// Without another key for this long, the typing is over.
const OVER: f64 = 4.0;

#[derive(Default)]
pub struct Typing { input: Option<u32>, keys: u32, last: f64, mouse: f64 }

impl Typing {
    /// `input` is the time of the last input of any kind as Windows tells it, `mouse` whether the mouse did anything.
    pub fn now(&mut self, now: f64, input: u32, mouse: bool) -> bool {
        let new = self.input.replace(input).is_some_and(|i| i != input);
        if mouse { (self.mouse, self.keys) = (now, 0); }
        else if new && now - self.mouse > STILL { (self.keys, self.last) = (self.keys + 1, now); }
        if now - self.last > OVER { self.keys = 0; }
        self.keys >= KEYS
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn after_typing() -> (Typing, f64) {
        let (mut t, mut now) = (Typing::default(), 10.0);
        t.now(now, 1, true);
        for i in 0..20 { now += 0.2; t.now(now, 2 + i, false); }
        (t, now)
    }
    #[test]
    fn typing_shows_while_the_mouse_lies_still() { let (mut t, now) = after_typing(); assert!(t.now(now + 0.1, 21, false)); }
    #[test]
    fn the_mouse_ends_it_at_once() { let (mut t, now) = after_typing(); assert!(!t.now(now + 0.1, 50, true) && !t.now(now + 0.3, 51, false)); }
    #[test]
    fn it_ends_by_itself_after_the_last_key() { let (mut t, now) = after_typing(); assert!(t.now(now + 3.0, 21, false) && !t.now(now + 5.0, 21, false)); }
    /// Seconds from the first key until it shows, with six keys a second, for a cat whose picture stays right for `wait`.
    fn notices(wait: f32, from: f64) -> f64 {
        let (mut t, mut now) = (Typing::default(), 0.0);
        let pace = crate::pace::Pace::default();
        t.now(now, 0, true);
        loop {
            now += pace.next(now, wait, false, 1.0 / 75.0, crate::pace::LISTEN).sleep;
            let keys = if now < from { 0 } else { 1 + ((now - from) * 6.0) as u32 };
            if t.now(now, keys, false) { return now - from; }
        }
    }
    #[test]
    fn it_shows_as_soon_in_a_cat_that_sleeps_as_in_one_that_moves() {
        let all: Vec<f64> = [0.0, 0.05, 0.3, 1.0, f32::INFINITY].into_iter().flat_map(|w| (0..20).map(move |i| notices(w, 10.0 + i as f64 * 0.113))).collect();
        let (least, most) = all.iter().fold((9.0f64, 0.0f64), |(a, b), &x| (a.min(x), b.max(x)));
        assert!(most <= 0.55 && most - least <= 0.4, "between {least:.2} and {most:.2} s");
    }
    #[test]
    fn one_key_or_none_is_not_typing() {
        let mut t = Typing::default();
        assert!(!t.now(5.0, 1, false) && !t.now(6.0, 1, false) && !t.now(7.0, 2, false) && !t.now(7.1, 2, false));
    }
    #[test]
    fn moving_the_mouse_is_not_typing() {
        let mut t = Typing::default();
        for i in 0..500 { assert!(!t.now(5.0 + i as f64 * 0.01, i, i % 3 == 0)); }
    }
    #[test]
    fn a_sleeping_cat_that_only_looks_up_every_two_seconds_notices_too() {
        let mut t = Typing::default();
        t.now(0.0, 0, true);
        assert!((1..6).map(|i| t.now(i as f64 * 2.0, i, false)).last().unwrap());
    }
}

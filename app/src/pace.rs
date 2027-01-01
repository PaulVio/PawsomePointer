//! The rhythm: when to draw, and how long it may sleep.
pub struct Next { pub sleep: f64, pub wake_on_mouse: bool }

/// Shortest time between two drawings: at most 80 a second, whatever the screen can do.
const MIN_DRAW: f64 = 0.0123;
/// After a mouse event it keeps to the rhythm of the screen for this long instead of waking for every event.
const BUSY: f64 = 0.1;
/// Even asleep it looks up now and then: some programs hide mouse events from others.
pub const GLANCE: f64 = 2.0;
/// Someone may begin to type at any time. Windows does not wake it for that, so it looks more often, whatever it is doing.
pub const LISTEN: f64 = 0.2;

/// Times are in seconds since the start.
#[derive(Default)]
pub struct Pace { drawn: Option<f64>, busy: f64 }

impl Pace {
    pub fn mouse(&mut self, now: f64) { self.busy = now + BUSY; }
    pub fn drew(&mut self, now: f64) { self.drawn = Some(now); }
    /// `wait` is how long the brain says a picture stays right, `changed` whether the last one is out of date.
    pub fn draw(&self, now: f64, wait: f32, changed: bool) -> bool {
        let rest = if wait.is_finite() { wait as f64 } else { 0.0 };
        changed && self.drawn.is_none_or(|t| now - t >= rest.max(MIN_DRAW) - 0.0005)
    }
    pub fn next(&self, now: f64, wait: f32, changed: bool, refresh: f64, glance: f64) -> Next {
        if wait == 0.0 || changed || now < self.busy { Next { sleep: refresh, wake_on_mouse: false } }
        else { Next { sleep: (wait as f64).min(glance), wake_on_mouse: true } }
    }
    /// When the next tick is due. It keeps the beat: counted from when this one was due, not from when it got done.
    /// Many messages may wake the loop early. Each of them must not put it off by one more.
    pub fn due(due: f64, now: f64, sleep: f64, refresh: f64) -> f64 {
        if sleep <= refresh && now - due < refresh { (due + refresh).min(now + refresh) } else { now + sleep }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs the loop for `secs` on a screen of `hz` and counts wake-ups and drawings. `mouse` is events per second.
    fn count(secs: f64, hz: f64, wait: f32, mouse: f64) -> (f64, f64) {
        let (mut p, mut now, mut wakes, mut draws) = (Pace::default(), 0.0, 0, 0);
        while now < secs {
            wakes += 1;
            if p.draw(now, wait, wait.is_finite()) { draws += 1; p.drew(now); }
            let n = p.next(now, wait, false, 1.0 / hz, GLANCE);
            let event = if mouse > 0.0 { ((now * mouse).floor() + 1.0) / mouse } else { f64::MAX };
            if n.wake_on_mouse && event < now + n.sleep { now = event + 1e-9; p.mouse(now); } else { now += n.sleep; }
        }
        (wakes as f64 / secs, draws as f64 / secs)
    }

    #[test]
    fn many_messages_do_not_put_off_the_next_tick() {
        for (hz, news) in [(60.0, 125.0), (74.0, 250.0), (144.0, 500.0)] {
            let (mut now, mut due, refresh) = (0.0, 0.0, 1.0 / hz);
            // Each message wakes the loop early.
            for _ in 0..500 { due = Pace::due(due, now, refresh, refresh); now = due.min(now + 1.0 / news); }
            assert!(due - now <= refresh, "{hz} Hz: sleeps for {} s afterwards", due - now);
        }
        // On time or a little late, the beat stays.
        assert_eq!(Pace::due(1.0, 1.0, 0.0125, 0.0125), 1.0125);
        assert_eq!(Pace::due(1.0, 1.004, 0.0125, 0.0125), 1.0125);
    }

    #[test]
    fn moving_follows_the_screen_but_draws_at_most_80_times() {
        for (hz, least) in [(60.0, 59.0), (74.0, 73.0), (144.0, 70.0), (240.0, 58.0)] {
            let (wakes, draws) = count(10.0, hz, 0.0, 1000.0);
            assert!((wakes - hz).abs() < 1.0 && draws >= least && draws <= 81.0, "{hz} Hz: {wakes} wakes, {draws} drawings");
        }
    }

    #[test]
    fn a_fast_mouse_never_wakes_it_a_thousand_times() {
        for wait in [1.0 / 20.0, f32::INFINITY] {
            let (wakes, draws) = count(10.0, 144.0, wait, 1000.0);
            assert!(wakes < 165.0, "{wakes} wakes a second");
            assert!(draws <= 21.0, "{draws} drawings");
        }
    }

    #[test]
    fn resting_wakes_only_when_needed() {
        let (wakes, draws) = count(20.0, 144.0, 1.0 / 20.0, 0.0);
        assert!(wakes < 22.0 && draws > 18.0, "{wakes} {draws}");
        let (wakes, draws) = count(20.0, 144.0, f32::INFINITY, 0.0);
        assert!(wakes <= 1.0 && draws == 0.0, "asleep: {wakes} {draws}");
    }

    #[test]
    fn a_change_that_was_too_early_to_draw_is_not_forgotten() {
        let mut p = Pace::default();
        p.drew(1.0);
        assert!(!p.draw(1.004, f32::INFINITY, true));
        assert!(p.next(1.004, f32::INFINITY, true, 1.0 / 144.0, GLANCE).sleep < 0.01);
    }
}

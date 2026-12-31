//! A made-up mouse for testing and measuring. It never touches the real one.
use paw_core::brain::{Brain, Button};
use paw_core::math::{v2, V2};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Demo { Walk, Run, Tap, Both, Drag, Scroll, Stroke, Shake, Sit, Sleep }

impl Demo {
    pub fn parse(name: &str) -> Option<Demo> {
        Some(match name { "walk" => Demo::Walk, "run" => Demo::Run, "tap" => Demo::Tap, "both" => Demo::Both, "drag" => Demo::Drag,
            "scroll" => Demo::Scroll, "stroke" => Demo::Stroke, "shake" => Demo::Shake, "sit" => Demo::Sit, "sleep" => Demo::Sleep, _ => return None })
    }
    /// Where the pretended pointer is after `t` seconds, going round `middle`.
    pub fn pointer(self, t: f32, middle: V2) -> V2 {
        match self {
            Demo::Stroke => return middle + v2((t * 3.0 * TAU).sin() * 60.0, 0.0),
            Demo::Shake => return middle + v2((t * 5.0 * TAU).sin() * 260.0, 0.0),
            _ => {}
        }
        let (speed, r) = match self { Demo::Walk => (55.0, 160.0), Demo::Run => (900.0, 330.0), Demo::Drag => (600.0, 250.0), _ => (0.0, 0.0) };
        let a = if r > 0.0 { (t * speed / (TAU * r)).fract() * TAU } else { 0.0 };
        middle + v2(a.cos(), a.sin()) * r
    }
    /// Uses the buttons and the wheel at time `now`. `done` is how often it has, and comes back with this time counted.
    pub fn act(self, now: f64, done: u32, b: &mut Brain) -> u32 {
        let every = match self { Demo::Tap => 0.7, Demo::Both => 1.0, Demo::Scroll => 0.1, Demo::Drag => f64::MAX, _ => return done };
        if done > 0 && now <= done as f64 * every { return done; }
        match self {
            Demo::Tap => b.click(if done % 3 == 2 { Button::Right } else { Button::Left }),
            Demo::Both => b.click(Button::Middle),
            Demo::Scroll => b.scroll(false),
            _ => b.press(true),
        }
        done + 1
    }
    /// Seconds to let pass before the start, so that it already sits or sleeps.
    pub fn head_start(self) -> f32 { match self { Demo::Sit => 4.0, Demo::Sleep => 32.0, _ => 1.0 } }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_pretended_pointer_never_leaps() {
        for d in [Demo::Walk, Demo::Run, Demo::Tap, Demo::Drag] { for i in 0..60_000 {
            let p = |i: i32| d.pointer(i as f32 / 100.0, v2(900.0, 500.0));
            assert!((p(i) - p(i + 1)).len() < 9.6, "{d:?} at {i}");
        } }
    }
}

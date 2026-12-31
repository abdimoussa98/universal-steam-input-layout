//! Drawing only. Every hardware report still reaches the layout without waiting for a preview.
use crate::core::PadContact;
use std::collections::VecDeque;

// Reports run from -1000 to 1000 across a pad. Distances are from landing,
// except for the small tolerance around the most recent resting position.
const WIDTH: f64 = 2000.;
const TRAVEL: f64 = WIDTH * 0.07;
const JITTER: f64 = WIDTH * 0.03;
const SPEED_PER_MS: f64 = WIDTH / 1000.;
const WINDOW: u64 = 60;
const DWELL: u64 = 180;
type Point = [f64; 2];

fn distance(a: Point, b: Point) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

#[derive(Default)]
pub(super) struct PadIntent {
    recent: VecDeque<(u64, Point)>,
    origin: Point,
    anchor: Point,
    quiet: u64,
    expanded: bool,
    moving: bool,
}

impl PadIntent {
    pub(super) fn report(&mut self, now: u64, pad: &PadContact, second: bool) {
        if !pad.touching {
            self.recent.clear();
            return;
        }
        let at = pad.position.map(f64::from);
        if self.recent.is_empty() {
            self.origin = at;
            self.anchor = at;
            self.quiet = now;
            self.expanded = false;
            self.moving = second;
        } else if self.moving {
            return;
        }
        let speed = self.speed(now, at);
        self.moving |= distance(at, self.origin) >= TRAVEL && speed >= SPEED_PER_MS;
        // Once open, small or slow adjustments can aim at another click binding.
        self.expanded |= now - self.quiet >= DWELL;
        if distance(at, self.anchor) > JITTER {
            self.quiet = now;
            self.anchor = at;
        }
    }

    // Use the original report timestamps, even for a burst between two paints.
    // Interpolate at the window boundary, but never smooth across a long rest.
    fn speed(&mut self, now: u64, at: Point) -> f64 {
        if self.recent.back().is_some_and(|s| s.0 == now) {
            self.recent.pop_back();
        }
        self.recent.push_back((now, at));
        while self.recent.get(1).is_some_and(|s| now - s.0 >= WINDOW) {
            self.recent.pop_front();
        }
        let (start, mut from) = self.recent[0];
        let elapsed = now - start;
        if elapsed > WINDOW {
            let (next, to) = self.recent[1];
            if next - start <= WINDOW {
                let f = (elapsed - WINDOW) as f64 / (next - start) as f64;
                from = std::array::from_fn(|i| from[i] + (to[i] - from[i]) * f);
            }
        }
        distance(at, from) / elapsed.clamp(16, WINDOW) as f64
    }

    pub(super) fn overlay(&self, now: u64) -> Option<&'static str> {
        if self.recent.is_empty() {
            None
        } else if self.moving {
            Some("touch")
        } else if self.expanded || now.saturating_sub(self.quiet) >= DWELL {
            Some("click")
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn move_to(p: &mut PadIntent, now: u64, x: i16) {
        p.report(
            now,
            &PadContact {
                position: [x, 0],
                touching: true,
            },
            false,
        );
    }

    #[test]
    fn movement_needs_both_thresholds_in_the_same_window() {
        for (end, expected) in [(139, "click"), (140, "touch")] {
            let mut p = PadIntent::default();
            // At 80 ms the 60 ms window starts halfway through the first interval.
            move_to(&mut p, 0, 0);
            move_to(&mut p, 40, 40);
            move_to(&mut p, 80, end);
            assert_eq!(p.overlay(300), Some(expected));
        }
        let mut p = PadIntent::default();
        move_to(&mut p, 0, 0);
        move_to(&mut p, 40, 42);
        move_to(&mut p, 80, 140);
        assert_eq!(p.overlay(300), Some("click"));
    }

    #[test]
    fn jitter_and_multiple_reports_in_one_millisecond() {
        let mut p = PadIntent::default();
        move_to(&mut p, 0, 0);
        move_to(&mut p, 90, 60);
        move_to(&mut p, 90, 55);
        assert_eq!(p.overlay(179), None);
        assert_eq!(p.overlay(180), Some("click"));
        move_to(&mut p, 400, 200);
        assert_eq!(p.overlay(401), Some("touch"));
    }
}

//! Smooth exponential slide-in / slide-out animation matching original BetterF3's `DebugMixin`.
//!
//! Original BetterF3 updates `xPos` every 10 ms via:
//! `i = ((START_X_POS / 2 + xPos) / 10) - 9` (= `xPos / 10 + 1`),
//! subtracting `i` while opening from `200 -> 0` (exponential ease-out) and adding `i` while
//! closing from `0 -> 300` (exponential ease-in).
//!
//! Solving the corresponding continuous ODE `dx/dt = ∓10 * speed * (x + 10)` gives:
//! - Opening: `x(t + dt) = (x(t) + 10) * exp(-10 * speed * dt) - 10`
//! - Closing: `x(t + dt) = (x(t) + 10) * exp(+10 * speed * dt) - 10`
//!
//! This preserves BetterF3's signature snappy deceleration on open and smooth acceleration on
//! close while remaining frame-rate-independent at any refresh rate.

use std::time::Instant;

/// Starting off-screen horizontal offset when opening, matching BetterF3's `START_X_POS = 200`.
pub const START_X_OFFSET: f32 = 200.0;

/// Off-screen horizontal threshold where closing completes, matching BetterF3's `xPos >= 300`.
pub const CLOSE_X_OFFSET: f32 = 300.0;

/// Exponential rate constant matching BetterF3's `xPos / 10` per `10 ms` tick (`0.1 / 0.01s = 10/s`).
const DECAY_RATE_PER_SEC: f32 = 10.0;

/// Additive floor matching BetterF3's `+ 1 px` per `10 ms` tick (`1 / 0.1 = 10 px`).
const ASYMPTOTE_OFFSET: f32 = 10.0;

/// Animation state for the BetterF3 debug HUD.
#[derive(Debug)]
pub struct SlideAnimation {
    /// Whether the user has toggled the BetterF3 overlay open.
    pub open: bool,
    /// Current horizontal offset in GUI pixels (`0.0` = fully visible, `CLOSE_X_OFFSET` = hidden).
    pub x_offset: f32,
    /// Last frame timestamp used for frame-rate-independent stepping.
    last_update: Option<Instant>,
}

impl Default for SlideAnimation {
    fn default() -> Self {
        Self {
            open: false,
            x_offset: CLOSE_X_OFFSET,
            last_update: None,
        }
    }
}

impl SlideAnimation {
    /// Toggle open/closed state.
    pub fn toggle(&mut self, enable_animations: bool) {
        self.set_open(!self.open, enable_animations);
    }

    /// Explicitly set open/closed state.
    pub fn set_open(&mut self, open: bool, enable_animations: bool) {
        self.open = open;
        self.last_update = Some(Instant::now());
        if !enable_animations {
            self.x_offset = if open { 0.0 } else { CLOSE_X_OFFSET };
        } else if open {
            // Start from `START_X_OFFSET` when fully closed, or smoothly reverse if mid-close.
            self.x_offset = self.x_offset.min(START_X_OFFSET);
        }
    }

    /// Whether the HUD should be drawn this frame (either open or still sliding out).
    pub fn is_visible(&self) -> bool {
        self.open || self.x_offset < CLOSE_X_OFFSET - 0.5
    }

    /// Advance the slide animation by elapsed wall time and return the current pixel offset.
    pub fn step(&mut self, enable_animations: bool, animation_speed: f64) -> f32 {
        let now = Instant::now();
        let dt_secs = self
            .last_update
            .map(|prev| now.saturating_duration_since(prev).as_secs_f32())
            .unwrap_or(0.0)
            .min(0.1);
        self.last_update = Some(now);
        self.step_dt(dt_secs, enable_animations, animation_speed)
    }

    /// Pure deterministic step helper for unit testing.
    pub fn step_dt(&mut self, dt_secs: f32, enable_animations: bool, animation_speed: f64) -> f32 {
        if !enable_animations {
            self.x_offset = if self.open { 0.0 } else { CLOSE_X_OFFSET };
            return self.x_offset;
        }
        let dt = dt_secs.max(0.0);
        if dt == 0.0 {
            return self.x_offset;
        }
        let speed = animation_speed.clamp(0.1, 10.0) as f32;
        let k = DECAY_RATE_PER_SEC * speed * dt;
        if self.open {
            if self.x_offset > 0.0 {
                let next = (self.x_offset + ASYMPTOTE_OFFSET) * (-k).exp() - ASYMPTOTE_OFFSET;
                self.x_offset = if next <= 0.05 { 0.0 } else { next };
            }
        } else if self.x_offset < CLOSE_X_OFFSET {
            let next = (self.x_offset + ASYMPTOTE_OFFSET) * k.exp() - ASYMPTOTE_OFFSET;
            self.x_offset = next.min(CLOSE_X_OFFSET);
        }
        self.x_offset
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snaps_immediately_when_animations_disabled() {
        let mut anim = SlideAnimation::default();
        assert!(!anim.is_visible());
        anim.toggle(false);
        assert!(anim.is_visible());
        assert_eq!(anim.x_offset, 0.0);
        anim.toggle(false);
        assert!(!anim.is_visible());
        assert_eq!(anim.x_offset, CLOSE_X_OFFSET);
    }

    #[test]
    fn slides_in_and_out_with_exponential_easing() {
        let mut anim = SlideAnimation::default();
        anim.set_open(true, true);
        assert_eq!(anim.x_offset, START_X_OFFSET);

        // Opening uses ease-out: first 50ms covers significantly more distance than the next 50ms.
        let p1 = anim.step_dt(0.05, true, 1.0);
        let p2 = anim.step_dt(0.05, true, 1.0);
        let first_delta = START_X_OFFSET - p1;
        let second_delta = p1 - p2;
        assert!(first_delta > second_delta * 1.4, "expected ease-out: {first_delta} vs {second_delta}");

        let done = anim.step_dt(0.5, true, 1.0);
        assert_eq!(done, 0.0);

        // Closing uses ease-in: second 50ms covers significantly more distance than the first 50ms.
        anim.set_open(false, true);
        assert!(anim.is_visible());
        let c1 = anim.step_dt(0.05, true, 1.0);
        let c2 = anim.step_dt(0.05, true, 1.0);
        let close_first = c1 - 0.0;
        let close_second = c2 - c1;
        assert!(close_second > close_first * 1.4, "expected ease-in: {close_first} vs {close_second}");

        let closed = anim.step_dt(0.5, true, 1.0);
        assert_eq!(closed, CLOSE_X_OFFSET);
        assert!(!anim.is_visible());
    }
}

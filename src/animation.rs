//! Smooth horizontal slide-in / slide-out animation matching BetterF3's `Utils` animation.

use std::time::Instant;

/// Starting off-screen horizontal offset in GUI pixels.
pub const START_X_OFFSET: f32 = 200.0;

/// Animation state for the BetterF3 debug HUD.
#[derive(Debug)]
pub struct SlideAnimation {
    /// Whether the user has toggled the BetterF3 overlay open.
    pub open: bool,
    /// Current horizontal offset in GUI pixels (`0.0` = fully visible, `START_X_OFFSET` = hidden).
    pub x_offset: f32,
    /// Last frame timestamp used for frame-rate-independent stepping.
    last_update: Option<Instant>,
}

impl Default for SlideAnimation {
    fn default() -> Self {
        Self {
            open: false,
            x_offset: START_X_OFFSET,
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
            self.x_offset = if open { 0.0 } else { START_X_OFFSET };
        }
    }

    /// Whether the HUD should be drawn this frame (either open or still sliding out).
    pub fn is_visible(&self) -> bool {
        self.open || self.x_offset < START_X_OFFSET - 0.5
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
            self.x_offset = if self.open { 0.0 } else { START_X_OFFSET };
            return self.x_offset;
        }
        // BetterF3 moves ~600 GUI px/sec at speed 1.0 (closing/opening in ~0.33s).
        let speed = (animation_speed.clamp(0.1, 10.0) as f32) * 600.0;
        let delta = speed * dt_secs.max(0.0);
        if self.open {
            self.x_offset = (self.x_offset - delta).max(0.0);
        } else {
            self.x_offset = (self.x_offset + delta).min(START_X_OFFSET);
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
        assert_eq!(anim.x_offset, START_X_OFFSET);
    }

    #[test]
    fn slides_in_and_out_smoothly() {
        let mut anim = SlideAnimation::default();
        anim.set_open(true, true);
        let mid = anim.step_dt(0.1, true, 1.0);
        assert!(mid > 0.0 && mid < START_X_OFFSET);
        let done = anim.step_dt(0.5, true, 1.0);
        assert_eq!(done, 0.0);

        anim.set_open(false, true);
        assert!(anim.is_visible());
        let closing = anim.step_dt(0.1, true, 1.0);
        assert!(closing > 0.0 && closing < START_X_OFFSET);
        assert!(anim.is_visible());
        let closed = anim.step_dt(0.5, true, 1.0);
        assert_eq!(closed, START_X_OFFSET);
        assert!(!anim.is_visible());
    }
}

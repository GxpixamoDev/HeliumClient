//! A zoom session owns the wheel only while the player is zooming.
#[derive(Default)]
pub struct Session {
    latched: bool,
    steps: i32,
}

impl Session {
    pub fn tick(&mut self, toggle: bool, pressed: bool, held: bool) {
        self.latched = toggle && (self.latched ^ pressed);
        if !self.active(toggle, held) {
            self.steps = 0;
        }
    }

    pub fn active(&self, toggle: bool, held: bool) -> bool {
        if toggle { self.latched } else { held }
    }

    pub fn scroll(&mut self, steps: i32, base: f32) {
        // Clamp the accumulated steps too, so reversing at either limit works immediately.
        let limit = |factor: f32| (factor / base).log2() * 3.0;
        self.steps = self
            .steps
            .saturating_add(steps)
            .clamp(limit(1.0).floor() as i32, limit(10.0).ceil() as i32);
    }

    pub fn factor(&self, base: f32) -> f32 {
        (base * 2.0_f32.powf(self.steps as f32 / 3.0)).clamp(1.0, 10.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hold_releases_and_toggle_survives_key_up() {
        let mut zoom = Session::default();
        zoom.tick(false, true, true);
        assert!(zoom.active(false, true));
        zoom.scroll(3, 4.0);
        assert_eq!(zoom.factor(4.0), 8.0);
        zoom.tick(false, false, false);
        assert_eq!(zoom.factor(4.0), 4.0);
        zoom.tick(true, true, true);
        zoom.tick(true, false, false);
        assert!(zoom.active(true, false));
        zoom.tick(true, true, true);
        assert!(!zoom.active(true, true));
    }

    #[test]
    fn wheel_is_bounded_and_reverses_at_the_limits() {
        let mut zoom = Session::default();
        zoom.scroll(i32::MAX, 5.0);
        assert_eq!(zoom.factor(5.0), 10.0);
        zoom.scroll(-1, 5.0);
        assert!(zoom.factor(5.0) < 10.0);
        zoom.scroll(i32::MIN, 5.0);
        assert_eq!(zoom.factor(5.0), 1.0);
        zoom.scroll(1, 5.0);
        assert!(zoom.factor(5.0) > 1.0);
    }
}

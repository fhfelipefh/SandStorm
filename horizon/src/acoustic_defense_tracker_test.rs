#[cfg(test)]
mod acoustic_defense_tracker_rules {
    #[derive(Default)]
    struct Tracker {
        pylons: Vec<(String, [i32; 3], f64)>,
    }

    impl Tracker {
        fn register(&mut self, dim: &str, pos: [i32; 3], radius: f64) {
            self.pylons.push((dim.to_string(), pos, radius));
        }

        fn unregister(&mut self, dim: &str, pos: [i32; 3]) {
            self.pylons.retain(|(d, p, _)| !(d == dim && *p == pos));
        }

        fn clear(&mut self) {
            self.pylons.clear();
        }

        fn is_inside(&self, dim: &str, target: [i32; 3]) -> bool {
            self.pylons.iter().any(|(d, p, r)| {
                let dx = (target[0] - p[0]) as f64;
                let dy = (target[1] - p[1]) as f64;
                let dz = (target[2] - p[2]) as f64;
                d == dim && (dx * dx + dy * dy + dz * dz).sqrt() <= *r
            })
        }
    }

    #[test]
    fn should_return_false_when_no_pylons_registered() {
        let tracker = Tracker::default();
        assert!(!tracker.is_inside("overworld", [100, 64, 100]));
    }

    #[test]
    fn should_detect_position_inside_pylon_radius() {
        let mut tracker = Tracker::default();
        tracker.register("overworld", [100, 64, 100], 32.0);
        assert!(tracker.is_inside("overworld", [115, 64, 100]));
        assert!(tracker.is_inside("overworld", [132, 64, 100]));
        assert!(!tracker.is_inside("overworld", [133, 64, 100]));
    }

    #[test]
    fn should_isolate_pylons_by_dimension() {
        let mut tracker = Tracker::default();
        tracker.register("overworld", [100, 64, 100], 32.0);
        assert!(tracker.is_inside("overworld", [110, 64, 100]));
        assert!(!tracker.is_inside("nether", [110, 64, 100]));
    }

    #[test]
    fn should_unregister_pylon_correctly() {
        let mut tracker = Tracker::default();
        tracker.register("overworld", [100, 64, 100], 32.0);
        assert!(tracker.is_inside("overworld", [110, 64, 100]));
        tracker.unregister("overworld", [100, 64, 100]);
        assert!(!tracker.is_inside("overworld", [110, 64, 100]));
    }

    #[test]
    fn should_handle_multiple_pylons_and_clear_all() {
        let mut tracker = Tracker::default();
        tracker.register("overworld", [0, 64, 0], 20.0);
        tracker.register("overworld", [500, 64, 500], 40.0);
        assert!(tracker.is_inside("overworld", [10, 64, 0]));
        assert!(tracker.is_inside("overworld", [520, 64, 500]));
        assert!(!tracker.is_inside("overworld", [250, 64, 250]));
        tracker.clear();
        assert!(!tracker.is_inside("overworld", [10, 64, 0]));
        assert!(!tracker.is_inside("overworld", [520, 64, 500]));
    }
}

#[cfg(test)]
mod seismic_survival_handler_rules {
    use crate::seismic::SeismicTracker;
    use crate::weather::SandstormWeather;
    use std::fs;
    use std::path::PathBuf;

    const JAVA: &str = "src/main/java/com/fhfelipefh/sandstorm";

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn read(relative: &str) -> String {
        let path = repo_root().join(relative);
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    #[test]
    fn tracker_should_be_initialized_with_default_safe_zone() {
        let tracker = SeismicTracker::with_defaults();
        assert!((tracker.safe_zone_radius_blocks() - 96.0).abs() < 0.001);
        assert!(tracker.is_inside_safe_zone(0, 0));
    }

    #[test]
    fn record_vibration_should_register_in_tracker() {
        let mut tracker = SeismicTracker::with_defaults();
        tracker.reset();
        tracker.add_vibration(12, 14, 45.0);
        assert!((tracker.vibration(12, 14) - 45.0).abs() < 0.001);
    }

    #[test]
    fn movement_vibration_multiplier_should_be_full_when_weather_inactive() {
        let weather = SandstormWeather::new();
        assert!((weather.vibration_damping_factor() - 1.0).abs() < 0.001);
    }

    #[test]
    fn movement_vibration_multiplier_should_be_halved_during_active_storm() {
        let mut weather = SandstormWeather::new();
        weather.start_sandstorm(100, 1.0);
        for _ in 0..50 {
            weather.tick();
        }
        assert!((weather.vibration_damping_factor() - 0.50).abs() < 0.001);
    }

    #[test]
    fn should_recognize_safe_blocks_and_loose_sand() {
        let source = read(&format!("{JAVA}/content/survival/SeismicSurvivalHandler.java"));
        assert!(source.contains("isSeismicSafeBlock(BlockState state)"));
        assert!(source.contains("SANDSTONE"));
        assert!(source.contains("COBBLESTONE"));
    }
}

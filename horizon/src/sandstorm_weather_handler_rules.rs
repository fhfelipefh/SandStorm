#[cfg(test)]
mod sandstorm_weather_handler_rules {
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

    fn handler() -> String {
        read(&format!("{JAVA}/content/world/SandstormWeatherHandler.java"))
    }

    #[test]
    fn should_trigger_sandstorm_manually() {
        let mut weather = SandstormWeather::new();
        weather.start_sandstorm(500, 0.9);
        assert!(weather.is_active());
        assert_eq!(500, weather.remaining_ticks());
        assert!((weather.target_intensity() - 0.9).abs() < 0.001);
    }

    #[test]
    fn should_trigger_automatically_when_game_time_exceeds_threshold() {
        let source = handler();
        assert!(source.contains("gameTime >= nextSandstormGameTime"));
        assert!(source.contains("gameTime + 14000"));
    }

    #[test]
    fn stop_sandstorm_should_halt_weather() {
        let mut weather = SandstormWeather::new();
        weather.start_sandstorm(100, 0.8);
        weather.stop_sandstorm();
        assert_eq!(0, weather.remaining_ticks());
    }

    #[test]
    fn should_select_wind_sound_variations_based_on_intensity_and_roll() {
        let source = handler();
        assert!(source.contains("randomRoll < 0.20f"));
        assert!(source.contains("intensity < 0.35"));
        assert!(source.contains("intensity < 0.70"));
        for sound in [
            "WEATHER_SANDSTORM_WIND_HOWL",
            "WEATHER_SANDSTORM_WIND_LIGHT",
            "WEATHER_SANDSTORM_WIND_MEDIUM",
            "WEATHER_SANDSTORM_WIND_HEAVY",
        ] {
            assert!(source.contains(sound), "{sound}");
        }
    }

    #[test]
    fn new_world_should_have_at_least20_minutes_grace_period() {
        let source = handler();
        assert!(source.contains("NEW_WORLD_GRACE_PERIOD_TICKS = 24000L"));
    }
}

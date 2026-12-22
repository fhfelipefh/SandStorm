#[cfg(test)]
mod sandstorm_weather_command_rules {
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
    fn register_should_add_all_subcommands() {
        let source = read(&format!("{JAVA}/content/command/SandstormWeatherCommand.java"));
        for name in ["sandstorm", "start", "stop", "toggle", "weather"] {
            assert!(source.contains(&format!("\"{name}\"")), "{name}");
        }
    }

    #[test]
    fn weather_handler_state_can_be_toggled() {
        let mut weather = SandstormWeather::new();
        assert!(!weather.is_active());

        weather.start_sandstorm(6000, 0.85);
        assert!(weather.is_active());
        assert_eq!(6000, weather.remaining_ticks());
        assert!((weather.target_intensity() - 0.85).abs() < 0.001);

        weather.stop_sandstorm();
        assert!(!weather.is_active());
        assert_eq!(0, weather.remaining_ticks());
    }
}

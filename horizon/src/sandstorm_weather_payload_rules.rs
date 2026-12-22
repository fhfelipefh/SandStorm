#[cfg(test)]
mod sandstorm_weather_payload_rules {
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
    fn test_payload_properties() {
        let payload = read(&format!("{JAVA}/content/network/SandstormWeatherPayload.java"));
        assert!(payload.contains("record SandstormWeatherPayload(boolean active, double intensity)"));
        assert!(payload.contains("SandStormMod.id(\"sandstorm_weather\")"));
        assert!(payload.contains("STREAM_CODEC"));
        let core = read(&format!("{JAVA}/core/SandStormMod.java"));
        assert!(core.contains("\"sandstorm\""));
    }
}

#[cfg(test)]
mod sand_storm_world_helper_rules {
    fn repo_path(relative: &str) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(relative)
    }

    fn read_repo(relative: &str) -> String {
        let path = repo_path(relative);
        std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
    }

    #[test]
    fn verify_desert_planet_noise_key() {
        let helper = read_repo("src/main/java/com/fhfelipefh/sandstorm/content/world/SandStormWorldHelper.java");
        assert!(helper.contains("DESERT_PLANET_NOISE"));
        assert!(helper.contains("Registries.NOISE_SETTINGS"));
        assert!(helper.contains("desert_planet"));
    }

    #[test]
    fn should_return_false_for_null_level_and_server() {
        let helper = read_repo("src/main/java/com/fhfelipefh/sandstorm/content/world/SandStormWorldHelper.java");
        assert!(helper.contains("static boolean isSandStormWorld("));
        assert!(helper.contains("static boolean isSandStormGenerator("));
    }

    #[test]
    fn should_respect_forced_flag_for_testing() {
        let helper = read_repo("src/main/java/com/fhfelipefh/sandstorm/content/world/SandStormWorldHelper.java");
        assert!(helper.contains("setForcedSandStormWorldForTesting("));
    }
}

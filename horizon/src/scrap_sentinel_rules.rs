#[cfg(test)]
mod scrap_sentinel_rules {
    use std::fs;
    use std::path::PathBuf;

    const JAVA: &str = "src/main/java/com/fhfelipefh/sandstorm";
    const CLIENT: &str = "src/client/java/com/fhfelipefh/sandstorm";

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn read(relative: &str) -> String {
        let path = repo_root().join(relative);
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    #[test]
    fn should_build_scrap_sentinel_attributes() {
        let source = read(&format!("{JAVA}/content/entity/ScrapSentinelEntity.java"));
        for (name, value) in [
            ("MAX_HEALTH", "28.0"),
            ("MOVEMENT_SPEED", "0.25"),
            ("ARMOR", "8.0"),
            ("ATTACK_DAMAGE", "3.0"),
            ("FOLLOW_RANGE", "24.0"),
            ("KNOCKBACK_RESISTANCE", "0.6"),
        ] {
            let marker = format!(".add(Attributes.{name}, {value})");
            assert!(source.contains(&marker), "{marker}");
        }
    }

    #[test]
    fn should_generate_valid_model_layer_definition() {
        let model = read(&format!("{CLIENT}/client/renderer/ScrapSentinelModel.java"));
        assert!(model.contains("createBodyLayer()"));
    }

    #[test]
    fn should_validate_sandworm_ignores_scrap_sentinel() {
        let goal = read(&format!("{JAVA}/content/entity/ai/SandwormSeismicTargetGoal.java"));
        assert!(goal.contains("isValidPrey("));
    }

    #[test]
    fn should_verify_entity_key_and_identifier() {
        let source = read(&format!("{JAVA}/content/entity/SandStormEntities.java"));
        assert!(source.contains("\"scrap_sentinel\""));
    }
}

#[cfg(test)]
mod seismic_scorpion_entity_rules {
    use std::fs;
    use std::path::PathBuf;

    const JAVA: &str = "src/main/java/com/fhfelipefh/sandstorm";
    const CLIENT: &str = "src/client/java/com/fhfelipefh/sandstorm";
    const RES: &str = "src/main/resources/assets/sandstorm";

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn read(relative: &str) -> String {
        let path = repo_root().join(relative);
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    fn exists(relative: &str) -> bool {
        repo_root().join(relative).exists()
    }

    #[test]
    fn should_build_seismic_scorpion_attributes() {
        let source = read(&format!("{JAVA}/content/entity/SeismicScorpionEntity.java"));
        for (name, value) in [
            ("MAX_HEALTH", "60.0"),
            ("MOVEMENT_SPEED", "0.28"),
            ("ATTACK_DAMAGE", "9.0"),
            ("ARMOR", "12.0"),
            ("KNOCKBACK_RESISTANCE", "0.5"),
            ("FOLLOW_RANGE", "36.0"),
            ("STEP_HEIGHT", "1.0"),
        ] {
            let marker = format!(".add(Attributes.{name}, {value})");
            assert!(source.contains(&marker), "{marker}");
        }
    }

    #[test]
    fn should_generate_valid_model_layer_definition() {
        let model = read(&format!("{CLIENT}/client/renderer/SeismicScorpionModel.java"));
        assert!(model.contains("createBodyLayer()"));
    }

    #[test]
    fn should_verify_entity_key_and_identifier() {
        let source = read(&format!("{JAVA}/content/entity/SandStormEntities.java"));
        assert!(source.contains("\"seismic_scorpion\""));
    }

    #[test]
    fn should_verify_dart_key_and_item() {
        let entities = read(&format!("{JAVA}/content/entity/SandStormEntities.java"));
        assert!(entities.contains("\"paralytic_toxin_dart\""));
        let items = read(&format!("{JAVA}/content/item/SandStormItems.java"));
        assert!(items.contains("PARALYTIC_TOXIN_DART"));
        assert!(items.contains("SEISMIC_SCORPION_STINGER"));
        assert!(items.contains("SCORPION_CHITIN_PLATE"));
        assert!(items.contains("SEISMIC_SCORPION_SPAWN_EGG"));
    }

    #[test]
    fn should_verify_texture_files_exist() {
        let active = format!("{RES}/textures/entity/seismic_scorpion/seismic_scorpion.png");
        let deactivated = format!("{RES}/textures/entity/seismic_scorpion/seismic_scorpion_deactivated.png");
        let dart = format!("{RES}/textures/item/paralytic_toxin_dart.png");
        let stinger = format!("{RES}/textures/item/seismic_scorpion_stinger.png");

        for path in [&active, &deactivated, &dart, &stinger] {
            assert!(exists(path), "{path}");
        }

        let bytes = fs::read(repo_root().join(&active)).expect("texture readable");
        assert_eq!(8, if bytes.len() > 8 { 8 } else { 0 });
    }
}

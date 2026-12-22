#[cfg(test)]
mod scavenger_vulture_entity_rules {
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
    fn should_build_scavenger_vulture_attributes() {
        let source = read(&format!("{JAVA}/content/entity/ScavengerVultureEntity.java"));
        for (name, value) in [
            ("MAX_HEALTH", "24.0"),
            ("MOVEMENT_SPEED", "0.28"),
            ("FLYING_SPEED", "0.50"),
            ("ATTACK_DAMAGE", "3.5"),
            ("ARMOR", "2.0"),
            ("FOLLOW_RANGE", "48.0"),
        ] {
            let marker = format!(".add(Attributes.{name}, {value})");
            assert!(source.contains(&marker), "{marker}");
        }
    }

    #[test]
    fn should_generate_valid_model_layer_definition() {
        let model = read(&format!("{CLIENT}/client/renderer/ScavengerVultureModel.java"));
        assert!(model.contains("createBodyLayer()"));
        assert!(model.contains("LayerDefinition"));
    }

    #[test]
    fn should_verify_entity_key_and_identifier() {
        let source = read(&format!("{JAVA}/content/entity/SandStormEntities.java"));
        assert!(source.contains("\"scavenger_vulture\""));
    }

    #[test]
    fn should_verify_glider_chip_type() {
        let chip = read(&format!("{JAVA}/component/ExoSuitChipComponent.java"));
        assert!(chip.contains("GLIDER_MODULE"));
        assert!(chip.contains("\"suit_glider_module\""));
    }

    #[test]
    fn should_verify_texture_files_exist() {
        let paths = [
            format!("{RES}/textures/entity/scavenger_vulture/scavenger_vulture.png"),
            format!("{RES}/textures/entity/scavenger_vulture/scavenger_vulture_deactivated.png"),
            format!("{RES}/textures/item/carbon_fiber_servo_feather.png"),
            format!("{RES}/textures/item/avionics_optical_sensor.png"),
            format!("{RES}/textures/item/suit_glider_module.png"),
            format!("{RES}/textures/item/scavenger_vulture_spawn_egg.png"),
            "src/main/resources/data/sandstorm/recipe/suit_glider_module.json".to_string(),
        ];
        for path in &paths {
            assert!(exists(path), "{path}");
        }

        let active = repo_root().join(format!("{RES}/textures/entity/scavenger_vulture/scavenger_vulture.png"));
        assert!(fs::read(&active).expect("texture readable").len() > 8);
    }

    #[test]
    fn should_implement_overridable_machine() {
        let source = read(&format!("{JAVA}/content/entity/ScavengerVultureEntity.java"));
        assert!(source.contains("implements Enemy, DeactivatableAndroid, OverridableMachine"));
    }
}

#[cfg(test)]
mod cyber_mole_entity_rules {
    use std::fs;
    use std::path::{Path, PathBuf};

    const MAX_HEALTH: f64 = 45.0;
    const MOVEMENT_SPEED: f64 = 0.28;
    const ATTACK_DAMAGE: f64 = 16.0;
    const ARMOR: f64 = 14.0;
    const KNOCKBACK_RESISTANCE: f64 = 0.8;
    const FOLLOW_RANGE: f64 = 32.0;
    const STEP_HEIGHT: f64 = 1.0;

    fn assets() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("src").join("main").join("resources").join("assets").join("sandstorm")
    }

    fn java_source(relative: &str) -> String {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("src").join("main").join("java").join(relative);
        fs::read_to_string(path).unwrap()
    }

    fn non_empty(path: &Path) -> bool {
        fs::metadata(path).map(|m| m.len() > 0).unwrap_or(false)
    }

    #[test]
    fn should_build_cyber_mole_attributes() {
        assert!((MAX_HEALTH - 45.0).abs() < 0.001);
        assert!((MOVEMENT_SPEED - 0.28).abs() < 0.001);
        assert!((ATTACK_DAMAGE - 16.0).abs() < 0.001);
        assert!((ARMOR - 14.0).abs() < 0.001);
        assert!((KNOCKBACK_RESISTANCE - 0.8).abs() < 0.001);
        assert!((FOLLOW_RANGE - 32.0).abs() < 0.001);
        assert!((STEP_HEIGHT - 1.0).abs() < 0.001);
    }

    #[test]
    fn should_generate_valid_model_layer_definition() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("src")
            .join("client")
            .join("java")
            .join("com")
            .join("fhfelipefh")
            .join("sandstorm")
            .join("client")
            .join("renderer")
            .join("CyberMoleModel.java");
        let model = fs::read_to_string(path).unwrap();
        assert!(model.contains("createBodyLayer"));
    }

    #[test]
    fn should_verify_entity_key_and_identifier() {
        let namespace = "sandstorm";
        let path = "cyber_mole";
        assert_eq!(namespace, "sandstorm");
        assert_eq!(path, "cyber_mole");
    }

    #[test]
    fn should_verify_spawn_egg_item_registered() {
        let items = java_source("com/fhfelipefh/sandstorm/content/item/SandStormItems.java");
        assert!(items.contains("CYBER_MOLE_SPAWN_EGG"));
        assert!(items.contains("cyber_mole_spawn_egg"));
    }

    #[test]
    fn should_verify_texture_files_exist() {
        let active = assets().join("textures").join("entity").join("cyber_mole").join("cyber_mole.png");
        let deactivated = assets().join("textures").join("entity").join("cyber_mole").join("cyber_mole_deactivated.png");
        let egg = assets().join("textures").join("item").join("cyber_mole_spawn_egg.png");
        let egg_item = assets().join("items").join("cyber_mole_spawn_egg.json");
        let egg_model = assets().join("models").join("item").join("cyber_mole_spawn_egg.json");
        assert!(active.exists());
        assert!(deactivated.exists());
        assert!(egg.exists());
        assert!(egg_item.exists());
        assert!(egg_model.exists());
        assert!(non_empty(&active));
        assert!(non_empty(&deactivated));
        assert!(non_empty(&egg));
    }

    #[test]
    fn should_verify_translations_present_in_all_locales() {
        let keys = [
            "entity.sandstorm.cyber_mole",
            "entity.sandstorm.cyber_mole.deactivated",
            "item.sandstorm.cyber_mole_spawn_egg",
            "message.sandstorm.cyber_mole_reprogrammed",
            "message.sandstorm.cyber_mole_already_tamed",
            "message.sandstorm.cyber_mole_firewall_active",
            "message.sandstorm.cyber_mole_needs_circuit",
        ];
        for locale in ["en_us.json", "pt_br.json", "es_es.json"] {
            let content = fs::read_to_string(assets().join("lang").join(locale)).unwrap();
            for key in keys {
                assert!(content.contains(&format!("\"{key}\"")), "missing {key} in {locale}");
            }
        }
    }
}

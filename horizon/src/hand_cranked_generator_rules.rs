#[cfg(test)]
mod hand_cranked_generator_rules {
    use crate::thermal_generator::{ThermalGeneratorManager, BASIC_TRANSFER_RATE_PER_TICK};
    use std::fs;
    use std::path::PathBuf;

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn recipe(id: &str) -> String {
        let path = repo_root().join("src").join("main").join("resources").join("data").join("sandstorm").join("recipe").join(format!("{id}.json"));
        assert!(path.exists(), "{id} recipe exists");
        fs::read_to_string(path).unwrap()
    }

    fn key_section(json: &str) -> &str {
        let start = json.find("\"key\"").expect("key section");
        let open = start + json[start..].find('{').expect("key object");
        let close = open + json[open..].find('}').expect("key object end");
        &json[open..=close]
    }

    #[test]
    fn hand_cranked_generator_manager_provides_wpt_charge_within_radius() {
        let dim = "minecraft:overworld";
        let generator = [0, 64, 0];
        let mut manager = ThermalGeneratorManager::new();
        manager.register_generator(dim, generator, 40);

        assert_eq!(manager.wpt_charge_at(dim, [2, 64, 2]), BASIC_TRANSFER_RATE_PER_TICK);
        assert_eq!(manager.wpt_charge_at(dim, [30, 64, 30]), 0);

        manager.unregister_generator(dim, generator);
        assert_eq!(manager.wpt_charge_at(dim, [2, 64, 2]), 0);
    }

    #[test]
    fn basic_thermal_generator_recipe_must_not_require_copper_coil() {
        let json = recipe("basic_thermal_generator");
        let keys = key_section(&json);
        assert!(!keys.contains("copper_coil"));
        assert!(!keys.contains("circuit_board"));
    }

    #[test]
    fn hand_cranked_generator_recipe_must_exist_and_be_early_game() {
        let json = recipe("hand_cranked_generator");
        let keys = key_section(&json);
        assert!(!keys.contains("copper_coil"));
        assert!(!keys.contains("circuit_board"));
    }
}

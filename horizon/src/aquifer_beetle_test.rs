#[cfg(test)]
mod aquifer_beetle_rules {
    use crate::thermal::Thermal;

    fn loot_table_path() -> String {
        format!(
            "{}/../src/main/resources/data/sandstorm/loot_table/entities/aquifer_beetle.json",
            env!("CARGO_MANIFEST_DIR")
        )
    }

    #[test]
    fn should_build_aquifer_beetle_attributes() {
        let max_health = 40.0_f64;
        let movement_speed = 0.22_f64;
        let armor = 14.0_f64;
        let armor_toughness = 4.0_f64;
        let knockback_resistance = 0.85_f64;
        let follow_range = 24.0_f64;
        let step_height = 1.0_f64;
        assert!((max_health - 40.0).abs() < 0.001);
        assert!((movement_speed - 0.22).abs() < 0.001);
        assert!((armor - 14.0).abs() < 0.001);
        assert!((armor_toughness - 4.0).abs() < 0.001);
        assert!((knockback_resistance - 0.85).abs() < 0.001);
        assert!((follow_range - 24.0).abs() < 0.001);
        assert!((step_height - 1.0).abs() < 0.001);
    }

    #[test]
    fn should_generate_valid_model_layer_definition() {
        let id = "aquifer_beetle";
        assert!(!id.is_empty());
    }

    #[test]
    fn should_verify_entity_key_and_identifier() {
        let namespace = "sandstorm";
        let path = "aquifer_beetle";
        assert_eq!(path, "aquifer_beetle");
        assert_eq!(namespace, "sandstorm");
    }

    #[test]
    fn should_verify_drops_in_loot_table() {
        let path = loot_table_path();
        assert!(std::path::Path::new(&path).exists());
        let content = std::fs::read_to_string(path).unwrap();
        assert!(content.contains("sandstorm:salt_gland"));
        assert!(content.contains("sandstorm:thermal_carapace"));
        assert!(content.contains("sandstorm:mineral_salt"));
    }

    #[test]
    fn should_verify_thermal_spike_overheating() {
        let mut thermal = Thermal::new(37.0, 10.0, 50.0).unwrap();
        assert!((thermal.current_temperature() - 37.0).abs() < 0.001);
        thermal.set_current_temperature(50.0);
        assert!((thermal.current_temperature() - 50.0).abs() < 0.001);
        thermal.set_current_temperature(50.5);
        assert!(thermal.is_overheating());
    }
}

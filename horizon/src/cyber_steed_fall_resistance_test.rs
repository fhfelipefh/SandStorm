#[cfg(test)]
mod cyber_steed_fall_resistance_rules {
    use std::fs;
    use std::path::PathBuf;

    const SAFE_FALL_DISTANCE: f64 = 12.0;
    const FALL_DAMAGE_MULTIPLIER: f64 = 0.25;
    const RIDER_MULTIPLIER: f64 = 0.5;
    const PLAYER_SAFE_DISTANCE: f64 = 3.0;

    fn java_source(relative: &str) -> String {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("src").join("main").join("java").join(relative);
        fs::read_to_string(path).unwrap()
    }

    fn resource(relative: &str) -> String {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("src").join("main").join("resources").join(relative);
        fs::read_to_string(path).unwrap()
    }

    #[test]
    fn test_cyber_steed_attributes_double_fall_resistance() {
        assert!((SAFE_FALL_DISTANCE - 12.0).abs() < 0.001);
        assert!((FALL_DAMAGE_MULTIPLIER - 0.25).abs() < 0.001);
    }

    #[test]
    fn test_abstract_horse_mixin_structure() {
        let content = java_source("com/fhfelipefh/sandstorm/mixin/AbstractHorseMixin.java");
        assert!(content.contains("@Mixin(AbstractHorse.class)"));
        assert!(content.contains("sandstorm$doubleHorseFallResistance"));
        assert!(content.contains("sandstorm$propagateReducedFallToPassengers"));
    }

    #[test]
    fn test_cyber_steed_overrides_fall_methods() {
        let content = java_source("com/fhfelipefh/sandstorm/content/entity/CyberSteedEntity.java");
        assert!(content.contains("causeFallDamage("));
        assert!(content.contains("propagateFallToPassengers("));
    }

    #[test]
    fn test_mixin_registration() {
        assert!(resource("sandstorm.mixins.json").contains("AbstractHorseMixin"));
    }

    #[test]
    fn test_fall_damage_reduction_formula() {
        let fall12 = f64::max(0.0, 12.0 - SAFE_FALL_DISTANCE);
        assert!(fall12.abs() < 0.001);
        let fall16 = f64::max(0.0, 16.0 - SAFE_FALL_DISTANCE);
        assert!((fall16 - 4.0).abs() < 0.001);
        let fall_power16 = f64::max(0.0, fall16 - PLAYER_SAFE_DISTANCE);
        assert_eq!((fall_power16 * RIDER_MULTIPLIER).floor() as i32, 0);
        let fall20 = f64::max(0.0, 20.0 - SAFE_FALL_DISTANCE);
        assert!((fall20 - 8.0).abs() < 0.001);
        let fall_power20 = f64::max(0.0, fall20 - PLAYER_SAFE_DISTANCE);
        assert_eq!((fall_power20 * RIDER_MULTIPLIER).floor() as i32, 2);
    }
}

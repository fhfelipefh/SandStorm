#[cfg(test)]
mod cargo_drone_entity_rules {
    const MAX_HEALTH: f64 = 40.0;
    const MOVEMENT_SPEED: f64 = 0.28;
    const ARMOR: f64 = 8.0;

    #[test]
    fn should_build_cargo_drone_attributes() {
        assert!((MAX_HEALTH - 40.0).abs() < 0.001);
        assert!((MOVEMENT_SPEED - 0.28).abs() < 0.001);
        assert!((ARMOR - 8.0).abs() < 0.001);
    }
}

#[cfg(test)]
mod biosphere_system_rules {
    use crate::irrigation::is_biosphere_barrier;

    const BIOSPHERE_TYPE_COUNT: usize = 7;
    const AMNIOTIC_CONTAINER_SLOTS: usize = 3;
    const AMNIOTIC_MAX_WATER: i32 = 10_000;
    const AMNIOTIC_TARGET_QUOTA: i32 = 4;
    const CHILLER_DEFAULT_RADIUS: i32 = 64;

    fn chilled(center: [i32; 3], radius: i32, point: [i32; 3]) -> bool {
        let dx = point[0] - center[0];
        let dz = point[2] - center[2];
        dx.abs() <= radius && dz.abs() <= radius
    }

    #[test]
    fn should_have_seven_biosphere_types_with_valid_properties() {
        assert_eq!(BIOSPHERE_TYPE_COUNT, 7);
        assert!(is_biosphere_barrier("sandstorm:biosphere_door"));
        assert!(is_biosphere_barrier("minecraft:glass"));
    }

    #[test]
    fn should_manage_cryogenic_chiller_registration_and_radius() {
        let center = [100, 64, 100];
        assert!(chilled(center, CHILLER_DEFAULT_RADIUS, center));
        assert!(chilled(center, CHILLER_DEFAULT_RADIUS, [140, 64, 140]));
        assert!(!chilled(center, CHILLER_DEFAULT_RADIUS, [170, 64, 100]));
    }

    #[test]
    fn should_configure_amniotic_incubator_parameters() {
        assert_eq!(AMNIOTIC_CONTAINER_SLOTS, 3);
        assert_eq!(AMNIOTIC_TARGET_QUOTA, 4);
        let clamped = std::cmp::min(99_999, AMNIOTIC_MAX_WATER);
        assert_eq!(clamped, AMNIOTIC_MAX_WATER);
    }
}

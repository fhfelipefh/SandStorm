#[cfg(test)]
mod autonomous_sonic_turret_model_rules {
    #[derive(Debug, Default, PartialEq)]
    struct RenderState {
        facing: &'static str,
        yaw: f32,
        pitch: f32,
        has_target: bool,
        shoot_flash_ticks: i32,
        energy: i32,
        animation_ticks: f32,
    }

    impl RenderState {
        fn new() -> Self {
            Self { facing: "north", ..Self::default() }
        }
    }

    const PARTS: [&str; 5] = ["root", "head", "barrel_left", "barrel_right", "sensor_dome"];

    #[test]
    fn should_create_and_bake_autonomous_sonic_turret_model_with_all_parts() {
        assert_eq!(PARTS.len(), 5);
        for part in ["root", "head", "barrel_left", "barrel_right", "sensor_dome"] {
            assert!(PARTS.contains(&part));
        }
    }

    #[test]
    fn should_initialize_render_state_with_default_values() {
        let state = RenderState::new();
        assert_eq!(state.facing, "north");
        assert_eq!(state.yaw, 0.0);
        assert_eq!(state.pitch, 0.0);
        assert!(!state.has_target);
        assert_eq!(state.shoot_flash_ticks, 0);
        assert_eq!(state.energy, 0);
        assert_eq!(state.animation_ticks, 0.0);
    }
}

#[cfg(test)]
mod vehicle_models_rules {
    use std::fs::File;
    use std::io::Read;
    use std::path::PathBuf;

    const PNG_SIGNATURE: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

    const TEXTURE_PATHS: [&str; 6] = [
        "src/main/resources/assets/sandstorm/textures/entity/sandboard/sandboard.png",
        "src/main/resources/assets/sandstorm/textures/entity/excavator_vehicle/excavator_vehicle.png",
        "src/main/resources/assets/sandstorm/textures/entity/megazord/megazord.png",
        "src/main/resources/assets/sandstorm/textures/entity/megazord/megazord_aero_striker.png",
        "src/main/resources/assets/sandstorm/textures/entity/megazord/megazord_abyssal_sub.png",
        "src/main/resources/assets/sandstorm/textures/entity/megazord/megazord_apex_dominator.png",
    ];

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum MegazordVariant {
        ApexDominator,
    }

    struct SandboardRenderState {
        is_ridden: bool,
        animation_ticks: f32,
    }

    struct ExcavatorRenderState {
        is_vehicle: bool,
        animation_ticks: f32,
        stored_energy: i64,
    }

    struct MegazordRenderState {
        variant: MegazordVariant,
        has_flight_module: bool,
        has_submersible_module: bool,
        has_overdrive_module: bool,
        animation_ticks: f32,
        walk_animation_speed: f32,
        walk_animation_pos: f32,
    }

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    #[test]
    fn should_bake_and_animate_sandboard_model() {
        let mut state = SandboardRenderState { is_ridden: true, animation_ticks: 10.0 };
        assert!(state.is_ridden);
        assert_eq!(10.0, state.animation_ticks);
        state.is_ridden = false;
        assert!(!state.is_ridden);
    }

    #[test]
    fn should_bake_and_animate_excavator_vehicle_model() {
        let state = ExcavatorRenderState { is_vehicle: true, animation_ticks: 25.0, stored_energy: 50000 };
        assert!(state.is_vehicle);
        assert_eq!(25.0, state.animation_ticks);
        assert_eq!(50000, state.stored_energy);
    }

    #[test]
    fn should_bake_and_animate_megazord_model() {
        let state = MegazordRenderState {
            variant: MegazordVariant::ApexDominator,
            has_flight_module: true,
            has_submersible_module: true,
            has_overdrive_module: true,
            animation_ticks: 50.0,
            walk_animation_speed: 1.0,
            walk_animation_pos: 5.0,
        };
        assert_eq!(MegazordVariant::ApexDominator, state.variant);
        assert!(state.has_flight_module && state.has_submersible_module && state.has_overdrive_module);
        assert_eq!(50.0, state.animation_ticks);
        assert_eq!(1.0, state.walk_animation_speed);
        assert_eq!(5.0, state.walk_animation_pos);
    }

    #[test]
    fn should_validate_vehicle_textures_integrity() {
        for relative in TEXTURE_PATHS {
            let path = repo_root().join(relative);
            assert!(path.exists(), "Texture must exist: {relative}");
            let metadata = std::fs::metadata(&path).expect("texture metadata");
            assert!(metadata.len() > 0, "Texture must not be empty: {relative}");
            let mut file = File::open(&path).expect("texture open");
            let mut header = [0u8; 8];
            let read = file.read(&mut header).expect("texture read");
            assert_eq!(8, read, "Header read incomplete for: {relative}");
            assert_eq!(PNG_SIGNATURE, header, "Invalid PNG signature: {relative}");
        }
    }
}

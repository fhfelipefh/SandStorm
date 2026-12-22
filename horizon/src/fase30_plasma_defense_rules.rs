#[cfg(test)]
mod fase30_plasma_defense_rules {
    use std::fs;
    use std::path::{Path, PathBuf};

    const PNG_HEADER: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

    const BLOCK_TEXTURES: [&str; 14] = [
        "plasma_shield_generator_bottom",
        "plasma_shield_generator_side",
        "plasma_shield_generator_front",
        "plasma_shield_generator_front_active",
        "plasma_shield_generator_top",
        "kinetic_railgun_bottom",
        "kinetic_railgun_side",
        "kinetic_railgun_front",
        "kinetic_railgun_front_lit",
        "kinetic_railgun_top",
        "acoustic_defense_pylon_bottom",
        "acoustic_defense_pylon_side",
        "acoustic_defense_pylon_side_active",
        "acoustic_defense_pylon_top",
    ];

    const ITEM_TEXTURES: [&str; 3] = ["kinetic_slug", "superconductor_toroid", "plasma_focus_crystal"];

    fn horizon_path(relative: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
    }

    fn assert_png(path: &Path) {
        assert!(path.exists(), "texture must exist: {}", path.display());
        assert!(fs::metadata(path).unwrap().len() > 0, "texture must not be empty: {}", path.display());
        let bytes = fs::read(path).unwrap();
        assert!(bytes.len() >= 8, "texture too small: {}", path.display());
        assert_eq!(&bytes[..8], &PNG_HEADER, "invalid PNG header: {}", path.display());
    }

    #[test]
    #[ignore = "no crate counterpart: ResourceKey.create and SandStormMod.itemKey need the Minecraft registry runtime"]
    fn should_register_phase30_block_and_item_keys() {}

    #[test]
    #[ignore = "no crate counterpart: AcousticDefenseTracker is Java-only"]
    fn should_test_acoustic_defense_tracker() {}

    #[test]
    #[ignore = "no crate counterpart: PlasmaShieldGeneratorBlockEntity is Java-only"]
    fn should_test_plasma_shield_block_entity_state() {}

    #[test]
    #[ignore = "no crate counterpart: KineticRailgunBlockEntity inventory needs the Minecraft container runtime"]
    fn should_test_kinetic_railgun_block_entity_inventory_and_energy() {}

    #[test]
    #[ignore = "no crate counterpart: AcousticDefensePylonBlockEntity is Java-only"]
    fn should_test_acoustic_pylon_block_entity_energy() {}

    #[test]
    fn should_verify_phase30_blockstates_and_models_exist() {
        for relative in [
            "assets/sandstorm/blockstates/plasma_shield_generator.json",
            "assets/sandstorm/blockstates/kinetic_railgun.json",
            "assets/sandstorm/blockstates/acoustic_defense_pylon.json",
            "assets/sandstorm/items/plasma_shield_generator.json",
            "assets/sandstorm/items/kinetic_railgun.json",
            "assets/sandstorm/items/acoustic_defense_pylon.json",
            "assets/sandstorm/items/kinetic_slug.json",
            "assets/sandstorm/items/superconductor_toroid.json",
            "assets/sandstorm/items/plasma_focus_crystal.json",
        ] {
            let path = horizon_path(relative);
            assert!(path.exists(), "missing: {relative}");
        }
    }

    #[test]
    fn should_verify_phase30_block_textures_have_valid_png_header() {
        for texture in BLOCK_TEXTURES {
            assert_png(&horizon_path(&format!("assets/sandstorm/textures/block/{texture}.png")));
        }
    }

    #[test]
    fn should_verify_phase30_item_textures_have_valid_png_header() {
        for texture in ITEM_TEXTURES {
            assert_png(&horizon_path(&format!("assets/sandstorm/textures/item/{texture}.png")));
        }
    }
}

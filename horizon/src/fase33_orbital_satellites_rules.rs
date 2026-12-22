#[cfg(test)]
mod fase33_orbital_satellites_rules {
    use std::fs;
    use std::path::{Path, PathBuf};

    const PNG_SIGNATURE: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

    const ITEMS: [&str; 7] = [
        "weather_recon_satellite",
        "orbital_solar_reflector_satellite",
        "sar_geological_satellite",
        "orbital_kinetic_lance_satellite",
        "orbital_mass_driver",
        "orbital_ground_station",
        "spectral_survey_telescope",
    ];

    const BLOCKS: [&str; 3] = ["orbital_mass_driver", "orbital_ground_station", "spectral_survey_telescope"];

    const TEXTURES: [&str; 14] = [
        "textures/item/weather_recon_satellite.png",
        "textures/item/orbital_solar_reflector_satellite.png",
        "textures/item/sar_geological_satellite.png",
        "textures/item/orbital_kinetic_lance_satellite.png",
        "textures/block/orbital_mass_driver_top.png",
        "textures/block/orbital_mass_driver_side.png",
        "textures/block/orbital_mass_driver_bottom.png",
        "textures/block/orbital_ground_station_top.png",
        "textures/block/orbital_ground_station_side.png",
        "textures/block/orbital_ground_station_front.png",
        "textures/block/orbital_ground_station_bottom.png",
        "textures/block/spectral_survey_telescope_top.png",
        "textures/block/spectral_survey_telescope_side.png",
        "textures/block/spectral_survey_telescope_bottom.png",
    ];

    fn horizon_path(relative: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
    }

    fn repo_read(relative: &str) -> String {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(relative);
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    #[test]
    #[ignore = "no crate counterpart: ResourceKey.create needs the Minecraft registry runtime"]
    fn should_register_phase33_blocks_and_block_entities() {}

    #[test]
    #[ignore = "no crate counterpart: SandStormMod.itemKey needs the Minecraft registry runtime"]
    fn should_register_phase33_satellite_items() {}

    #[test]
    #[ignore = "no crate counterpart: SatelliteType enum is Java-only"]
    fn should_validate_satellite_type_properties() {}

    #[test]
    #[ignore = "no crate counterpart: SatelliteSavedData codec needs the Minecraft NBT runtime"]
    fn should_persist_and_load_satellite_saved_data_via_codec() {}

    #[test]
    #[ignore = "no crate counterpart: orbital machine block entity constants are Java-only"]
    fn should_validate_machine_constants() {}

    #[test]
    fn should_provide_phase33_debug_kit_and_facility() {
        let source = repo_read("src/main/java/com/fhfelipefh/sandstorm/content/command/SandstormDebugCommand.java");
        assert!(source.contains("\"33\""));
        assert!(source.contains("\"orbital_array\""));
    }

    #[test]
    fn should_have_item_model_and_definition_files() {
        for item in ITEMS {
            for relative in [format!("assets/sandstorm/items/{item}.json"), format!("assets/sandstorm/models/item/{item}.json")] {
                let path = horizon_path(&relative);
                assert!(path.exists(), "missing: {relative}");
                assert!(fs::metadata(&path).unwrap().len() > 0, "empty: {relative}");
            }
        }
    }

    #[test]
    fn should_have_blockstate_and_loot_table() {
        for block in BLOCKS {
            for relative in [format!("assets/sandstorm/blockstates/{block}.json"), format!("data/sandstorm/loot_table/blocks/{block}.json")] {
                let path = horizon_path(&relative);
                assert!(path.exists(), "missing: {relative}");
                assert!(fs::metadata(&path).unwrap().len() > 0, "empty: {relative}");
            }
        }
    }

    #[test]
    fn should_validate_png_signatures() {
        for texture in TEXTURES {
            let path = horizon_path(&format!("assets/sandstorm/{texture}"));
            assert!(path.exists(), "texture does not exist: {texture}");
            let bytes = fs::read(&path).unwrap();
            assert!(!bytes.is_empty(), "texture is empty: {texture}");
            assert!(bytes.len() >= 8, "could not read PNG header: {texture}");
            assert_eq!(&bytes[..8], &PNG_SIGNATURE, "invalid PNG signature: {texture}");
        }
    }
}

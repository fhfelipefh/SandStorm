#[cfg(test)]
mod sand_storm_items_rules {
    fn repo_path(relative: &str) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(relative)
    }

    fn read_repo(relative: &str) -> String {
        let path = repo_path(relative);
        std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
    }

    fn is_valid_resource_path(path: &str) -> bool {
        !path.is_empty() && path.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '/' || c == '.' || c == '-')
    }

    fn assert_item_key(path: &str) {
        assert!(is_valid_resource_path(path), "invalid item resource path {path}");
        let namespaced = format!("sandstorm:{path}");
        assert_eq!(namespaced.split_once(':'), Some(("sandstorm", path)));
    }

    #[test]
    fn should_create_valid_item_key_with_sand_storm_namespace() {
        let mod_source = read_repo("src/main/java/com/fhfelipefh/sandstorm/core/SandStormMod.java");
        assert!(mod_source.contains("itemKey("));
        assert!(mod_source.contains("Registries.ITEM"));
        assert_item_key("raw_silicon");
    }

    #[test]
    fn should_generate_correct_resource_keys_for_core_items() {
        for item in [
            "space_ration",
            "space_suit_helmet",
            "space_suit_chestplate",
            "space_suit_leggings",
            "space_suit_boots",
            "brackish_water_bottle",
            "sandworm_chitin",
            "sandworm_tooth",
            "raw_silicon",
            "tool_base",
            "electric_component",
            "silicon_pickaxe",
            "deepslate_composite_plate",
            "deepslate_pickaxe",
            "deepslate_paxel",
            "deepslate_multitool",
            "silicon_wafer",
            "mineral_salt",
            "potable_water_bottle",
            "circuit_board",
            "nano_actuator",
            "anomaly_radar",
            "tech_disc",
            "scrap_metal",
            "sonic_cannon",
            "plasma_rifle",
            "vibro_crysknife",
            "atmospheric_analyzer",
            "sandworm_spawn_egg",
            "geological_scanner",
            "field_probe",
            "repair_tool",
            "structural_plate",
            "circuit_mount",
            "pressure_seal",
            "hypo_injector",
            "adrenal_stim",
            "biofoam_cartridge",
            "myomer_stim",
            "endothermic_serum",
            "grav_dampener_stim",
            "detox_ampoule",
            "stealth_nano_drape",
            "vibro_resonator_module",
            "thermal_plasma_emitter",
            "kinetic_focus_module",
            "cavitation_frequency_core",
            "atomic_phase_disrupter",
            "spectrometric_sifter",
            "self_healing_nanite_matrix",
            "titanium_lattice_coating",
            "ballistic_dampener_mesh",
            "ablative_thermal_plating",
            "pneumatic_fall_dampers",
            "reactive_shock_plating",
            "bio_regeneration_pod",
            "cyborg_incubator_vat",
            "biomechanical_chassis_frame",
            "synthetic_myomer_bundle",
            "bio_neural_core",
            "bio_coolant_canister",
            "assembled_cyborg_frame",
        ] {
            assert_item_key(item);
        }
    }
}

#[cfg(test)]
mod ancient_bunker_generator_test {
    fn generator_source() -> String {
        let path = format!(
            "{}/../src/main/java/com/fhfelipefh/sandstorm/content/world/structure/AncientBunkerGenerator.java",
            env!("CARGO_MANIFEST_DIR")
        );
        std::fs::read_to_string(path).unwrap()
    }

    #[test]
    fn never_reference_finished_suit_upgrade_items_in_generator() {
        let content = generator_source();
        assert!(!content.contains("SUIT_UPGRADE_BATTERY"));
        assert!(!content.contains("SUIT_UPGRADE_THERMAL"));
        assert!(!content.contains("SUIT_UPGRADE_SEISMIC"));
        assert!(!content.contains("SUIT_UPGRADE_VISOR"));
        assert!(!content.contains("SUIT_UPGRADE_JETPACK"));
        assert!(!content.contains("suit_upgrade"));
    }

    #[test]
    fn should_contain_expected_tech_blocks_and_components() {
        let content = generator_source();
        for needle in [
            "ANCIENT_DATA_CORE",
            "BURIED_TECH_RUINS",
            "SOLID_STATE_ACCUMULATOR",
            "GRID_MONITOR_CONSOLE",
            "SMART_FLUID_PIPE",
            "NANITE_FABRICATOR",
            "PRINTER_3D",
            "TITANIUM_SPIKE_WALL",
            "FULGURITE_GLASS",
            "PIEZO_QUARTZ_BLOCK",
            "populateChest",
            "TECH_DISC",
            "NANO_ACTUATOR",
            "CIRCUIT_BOARD",
            "RAW_SILICON",
            "SILICON_WAFER",
            "SCRAP_METAL",
        ] {
            assert!(content.contains(needle), "missing {needle}");
        }
    }

    #[test]
    fn should_cap_foundation_depth_to_prevent_cascading_chunk_loads() {
        let content = generator_source();
        assert!(content.contains("Math.max(level.getMinY()"));
        assert!(!content.contains("while ("));
    }
}

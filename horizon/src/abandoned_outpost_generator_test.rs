#[cfg(test)]
mod abandoned_outpost_generator_test {
    fn generator_source() -> String {
        let path = format!(
            "{}/../src/main/java/com/fhfelipefh/sandstorm/content/world/structure/AbandonedOutpostGenerator.java",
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
    fn should_have_mutually_exclusive_archetypes_for_partial_components() {
        let content = generator_source();
        assert!(content.contains("int archetype = random.nextInt("));
        assert!(content.contains("populateChest"));
        for block in [
            "REDSTONE_BLOCK",
            "CIRCUIT_BOARD",
            "BLUE_ICE",
            "MAGMA_BLOCK",
            "AMETHYST_SHARD",
            "TINTED_GLASS",
            "NANO_ACTUATOR",
            "SANDWORM_CHITIN",
            "TECH_DISC",
            "PROPELLANT_CARTRIDGE",
        ] {
            assert!(content.contains(block), "missing {block}");
        }
    }
}

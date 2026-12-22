#[cfg(test)]
mod colossal_castle_generator_test {
    fn generator_path() -> String {
        format!(
            "{}/../src/main/java/com/fhfelipefh/sandstorm/content/world/structure/ColossalCastleGenerator.java",
            env!("CARGO_MANIFEST_DIR")
        )
    }

    fn generator_source() -> String {
        std::fs::read_to_string(generator_path()).unwrap()
    }

    #[test]
    fn should_verify_generator_file_exists_and_has_architecture() {
        assert!(std::path::Path::new(&generator_path()).exists());
        let content = generator_source();
        for method in [
            "generateFoundationAndClearing",
            "generateOuterCurtainWalls",
            "generateCornerBastions",
            "generateSouthGatehouse",
            "generateColossalKeep",
            "generateCelestialSpire",
            "generateFoliageAndDetails",
        ] {
            assert!(content.contains(method), "missing {method}");
        }
    }

    #[test]
    fn should_verify_materials_and_features_are_present() {
        let content = generator_source();
        for block in [
            "STONE_BRICKS",
            "MOSSY_STONE_BRICKS",
            "CRACKED_STONE_BRICKS",
            "CHISELED_STONE_BRICKS",
            "POLISHED_BLACKSTONE",
            "SPRUCE_PLANKS",
            "DARK_OAK_PLANKS",
            "GOLD_BLOCK",
            "POLISHED_BLACKSTONE_STAIRS",
            "IRON_BARS",
            "VINE",
            "OAK_LEAVES",
            "ADVANCED_REFRACTION_LENS",
        ] {
            assert!(content.contains(block), "missing {block}");
        }
        assert!(!content.contains("SUIT_UPGRADE_BATTERY"));
    }
}

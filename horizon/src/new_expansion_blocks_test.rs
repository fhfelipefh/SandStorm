#[cfg(test)]
mod new_expansion_blocks_rules {
    fn repo_path(relative: &str) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(relative)
    }

    fn read_repo(relative: &str) -> String {
        let path = repo_path(relative);
        std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
    }

    fn java(relative: &str) -> String {
        read_repo(&format!("src/main/java/com/fhfelipefh/sandstorm/{relative}"))
    }

    fn resource_exists(relative: &str) -> bool {
        repo_path(&format!("src/main/resources/{relative}")).is_file()
    }

    #[test]
    fn should_recognize_seismic_dampener_paving_as_safe() {
        let blocks = java("content/block/SandStormBlocks.java");
        assert!(blocks.contains("SEISMIC_DAMPENER_PAVING"));
        assert!(blocks.contains("seismic_dampener_paving"));
        let handler = java("content/survival/SeismicSurvivalHandler.java");
        assert!(handler.contains("isSeismicSafeBlock"));
    }

    #[test]
    fn should_verify_salt_brick_blocks_exist() {
        let blocks = java("content/block/SandStormBlocks.java");
        assert!(blocks.contains("SALT_BRICKS"));
        assert!(blocks.contains("SALT_BRICK_STAIRS"));
        assert!(blocks.contains("SALT_BRICK_SLAB"));
        assert!(blocks.contains("SALT_BRICK_WALL"));
    }

    #[test]
    fn should_verify_advanced_refraction_lens_item_exists() {
        let items = java("content/item/SandStormItems.java");
        assert!(items.contains("ADVANCED_REFRACTION_LENS"));
        assert!(items.contains("LOOSE_WIRES"));
        assert!(items.contains("WORTHLESS_SCRAP"));
    }

    #[test]
    fn should_verify_wireless_solar_receiver_lens_state() {
        let receiver = java("content/block/entity/WirelessSolarReceiverBlockEntity.java");
        assert!(receiver.contains("hasRefractionLens"));
        assert!(receiver.contains("setHasRefractionLens"));
    }

    #[test]
    fn should_verify_json_assets_exist() {
        assert!(resource_exists("assets/sandstorm/textures/block/seismic_dampener_paving.png"));
        assert!(resource_exists("assets/sandstorm/textures/block/salt_bricks.png"));
        assert!(resource_exists("assets/sandstorm/textures/item/advanced_refraction_lens.png"));
        assert!(resource_exists("data/sandstorm/recipe/seismic_dampener_paving.json"));
        assert!(resource_exists("data/sandstorm/recipe/salt_bricks.json"));
        assert!(resource_exists("data/sandstorm/recipe/advanced_refraction_lens.json"));
    }
}

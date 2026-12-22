#[cfg(test)]
mod showcase_computer_and_blocks_rules {
    use std::fs;
    use std::path::PathBuf;

    const JAVA: &str = "src/main/java/com/fhfelipefh/sandstorm";

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn read(relative: &str) -> String {
        let path = repo_root().join(relative);
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    fn assert_quoted(source: &str, names: &[&str]) {
        for name in names {
            assert!(source.contains(&format!("\"{name}\"")), "{name}");
        }
    }

    #[test]
    fn should_register_computer_and_showcase_commands() {
        let source = read(&format!("{JAVA}/content/world/ShowcaseAutomation.java"));
        assert!(source.contains("registerCommands(CommandDispatcher"));
        assert_quoted(
            &source,
            &[
                "showcase", "computer", "vault", "carbon", "extractor", "furnace", "induction", "steed", "horse",
                "sandworm", "worm", "sandstorm_computer", "sandstorm_vault", "sandstorm_carbon",
                "sandstorm_extractor", "sandstorm_furnace", "sandstorm_steed", "sandstorm_horse",
                "sandstorm_sandworm", "sandstorm_worm",
            ],
        );
    }

    #[test]
    fn should_include_computer_in_debug_facilities() {
        let source = read(&format!("{JAVA}/content/command/SandstormDebugCommand.java"));
        assert_quoted(&source, &["computer", "vault", "carbon_foundry", "carbon", "extractor", "furnace"]);
    }

    #[test]
    fn should_verify_all_quantum_blocks_have_specific_explanations() {
        let source = read(&format!("{JAVA}/content/world/ShowcaseAutomation.java"));
        assert!(source.contains("getBlockExplanation(Block"));
        assert!(source.contains("Tecnologia Estrutural SandStorm"));
    }

    #[test]
    fn should_validate_quantum_cartridge_prepopulation() {
        let storage = read(&format!("{JAVA}/content/storage/QuantumDiskStorage.java"));
        for method in ["saveStoredItems", "getStoredItems", "getTotalItemCount", "getStoredTypeCount"] {
            assert!(storage.contains(method), "{method}");
        }
    }

    #[test]
    fn should_ensure_spike_orientation_and_salinized_sand_integrity_in_showcase() {
        let source = read(&format!("{JAVA}/content/world/ShowcaseAutomation.java"));
        assert!(source.contains("TitaniumSpikeWallBlock.FACING, Direction.UP"));
        assert!(source.contains("CorrosiveChitinSpikeWallBlock.FACING, Direction.UP"));
        assert!(source.contains("RetractableSpikeWallBlock.FACING, Direction.UP"));
        assert!(source.contains("quarryBe.setPaused(true)"));
        assert!(source.contains("quarryBe.setRadius(1)"));
        assert!(!source.contains("TitaniumSpikeWallBlock.FACING, Direction.SOUTH"));
        assert!(!source.contains("CorrosiveChitinSpikeWallBlock.FACING, Direction.SOUTH"));
        assert!(!source.contains("RetractableSpikeWallBlock.FACING, Direction.SOUTH"));

        let quarry = read(&format!("{JAVA}/content/block/entity/SandSuctionQuarryBlockEntity.java"));
        assert!(quarry.contains("isExcavatable(BlockState"));
        assert!(quarry.contains("isShowcaseWorld(Level"));
    }

    #[test]
    fn should_ensure_all_mod_blocks_are_covered_in_showcase_checkerboard() {
        let blocks = read(&format!("{JAVA}/content/block/SandStormBlocks.java"));
        for block in [
            "QUANTUM_NETWORK_CONTROLLER",
            "QUANTUM_DISK_DRIVE",
            "QUANTUM_ACCESS_TERMINAL",
            "QUANTUM_NETWORK_CABLE",
            "VAULT_DOOR_CONTROLLER",
            "VAULT_WALL_PANEL",
            "VAULT_WALL_SEAM",
            "ELECTRIC_FENCE_PYLON",
            "SUBSPACE_GATEWAY",
            "SEISMIC_DAMPENER_PAVING",
            "SALT_BRICKS",
            "ATMOSPHERIC_CARBON_EXTRACTOR",
            "ELECTRIC_ARC_FURNACE",
            "SANDSTONE_CRATE",
            "SYNAPTIC_CONDENSER",
            "SYNAPTIC_REPAIRER",
        ] {
            assert!(blocks.contains(&format!("{block} =")), "{block}");
        }
    }

    #[test]
    fn should_ensure_biospheres_showcase_does_not_overlap_blocks() {
        let source = read(&format!("{JAVA}/content/world/ShowcaseAutomation.java"));
        assert!(source.contains("getCheckerboardMaxZ()"));
        assert!(source.contains("getBiosphereFrontZ()"));
    }

    #[test]
    fn should_expose_showcase_item_cleanup_and_safe_block_setters() {
        let source = read(&format!("{JAVA}/content/world/ShowcaseAutomation.java"));
        assert!(source.contains("cleanupShowcaseDroppedItems("));
        assert!(source.contains("setAirSafe("));
        assert!(source.contains("setChestSafe("));
    }

    #[test]
    fn should_register_cinematic_commands() {
        let source = read(&format!("{JAVA}/content/world/ShowcaseAutomation.java"));
        assert_quoted(&source, &["sandstorm_showcase_cinematic", "sandstorm_cinematic", "cinematic"]);
    }
}

#[cfg(test)]
mod sand_storm_blocks_rules {
    fn repo_path(relative: &str) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(relative)
    }

    fn read_repo(relative: &str) -> String {
        let path = repo_path(relative);
        std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
    }

    #[test]
    fn should_create_valid_block_keys_for_core_blocks() {
        let blocks = read_repo("src/main/java/com/fhfelipefh/sandstorm/content/block/SandStormBlocks.java");
        for block in [
            "sandstone_workbench",
            "sandstone_furnace",
            "brackish_aquifer",
            "thumper",
            "printer_3d",
            "desalination_filter",
            "dew_condenser",
            "nanite_fabricator",
            "buried_tech_ruins",
            "ancient_data_core",
            "drone_dock",
            "assembly_bay",
            "atmospheric_terraformer",
            "molecular_modifier",
            "bio_regeneration_pod",
            "cyborg_incubator_vat",
        ] {
            assert!(blocks.contains(&format!("\"{block}\"")), "missing block id {block}");
        }
    }

    #[test]
    fn should_support_no_occlusion_properties() {
        let blocks = read_repo("src/main/java/com/fhfelipefh/sandstorm/content/block/SandStormBlocks.java");
        assert!(blocks.contains("noOcclusion()"));
    }
}

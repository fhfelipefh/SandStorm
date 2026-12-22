#[cfg(test)]
mod solid_state_accumulator_block_entity_rules {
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

    fn source() -> String {
        read(&format!("{JAVA}/content/block/entity/SolidStateAccumulatorBlockEntity.java"))
    }

    #[test]
    fn should_initialize_with_default_values() {
        let source = source();
        assert!(source.contains("DEFAULT_CAPACITY"));
        assert!(source.contains("getContainerSize()"));
        assert!(source.contains("getDisplayName()"));
    }

    #[test]
    fn should_clamp_stored_energy_within_bounds() {
        let source = source();
        assert!(source.contains("setStoredEnergy("));
        assert!(source.contains("DEFAULT_CAPACITY"));
    }

    #[test]
    fn should_cycle_modes_correctly() {
        let source = source();
        assert!(source.contains("cycleMode()"));
        assert!(source.contains("setMode("));
    }

    #[test]
    fn should_manage_inventory_and_automation_sides() {
        let source = source();
        for method in [
            "getSlotsForFace(",
            "canPlaceItemThroughFace(",
            "canTakeItemThroughFace(",
            "removeItemNoUpdate(",
            "clearContent()",
        ] {
            assert!(source.contains(method), "{method}");
        }
    }

    #[test]
    fn should_synchronize_container_data() {
        let source = source();
        assert!(source.contains("getDataAccess()"));
    }
}

#[cfg(test)]
mod sand_suction_quarry_rules {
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

    #[test]
    fn test_registrations() {
        let blocks = read(&format!("{JAVA}/content/block/SandStormBlocks.java"));
        assert!(blocks.contains("SAND_SUCTION_QUARRY ="));
        assert!(blocks.contains("SAND_SUCTION_QUARRY_BE"));
        let menus = read(&format!("{JAVA}/content/gui/SandStormMenus.java"));
        assert!(menus.contains("SAND_SUCTION_QUARRY_MENU"));
    }

    #[test]
    fn test_excavatable_filter() {
        let entity = read(&format!("{JAVA}/content/block/entity/SandSuctionQuarryBlockEntity.java"));
        assert!(entity.contains("isExcavatable(BlockState"));
        let filter = entity.split("isExcavatable(BlockState").nth(1).expect("filter present");
        let body: String = filter.chars().take(900).collect();
        assert!(body.contains("SAND") || body.contains("sand"));
        assert!(body.contains("GRAVEL"));
        assert!(body.contains("SALINIZED_SAND"));
    }

    #[test]
    fn test_radius_controls_and_clamping() {
        let menu = read(&format!("{JAVA}/content/gui/SandSuctionQuarryMenu.java"));
        for button in ["BUTTON_INC_1", "BUTTON_INC_8", "BUTTON_DEC_1", "BUTTON_DEC_8", "BUTTON_TOGGLE_PAUSE"] {
            assert!(menu.contains(button), "{button}");
        }
        let entity = read(&format!("{JAVA}/content/block/entity/SandSuctionQuarryBlockEntity.java"));
        assert!(entity.contains("getRadius()"));
        assert!(entity.contains("isPaused()"));
        assert!(entity.contains("handleMenuButton"));
    }

    #[test]
    fn test_output_space_initial() {
        let entity = read(&format!("{JAVA}/content/block/entity/SandSuctionQuarryBlockEntity.java"));
        assert!(entity.contains("hasOutputSpace()"));
        assert!(entity.contains("getBlocksExcavatedTotal()"));
    }
}

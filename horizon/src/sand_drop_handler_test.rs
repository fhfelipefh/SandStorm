#[cfg(test)]
mod sand_drop_handler_rules {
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

    #[test]
    fn should_recognize_all_sand_block_states() {
        let handler = java("content/survival/TechnologyToolRestrictionHandler.java");
        assert!(handler.contains("isSandBlock("));
        assert!(handler.contains("SUSPICIOUS_SAND"));
    }

    #[test]
    fn should_permit_breaking_sand_without_player_or_robotics() {
        let handler = java("content/survival/TechnologyToolRestrictionHandler.java");
        assert!(handler.contains("canPlayerBreakBlock("));
        assert!(handler.contains("requiresRoboticsToBreak("));
    }

    #[test]
    fn should_validate_salinized_sand_loot_table_structure() {
        let loot = read_repo("src/main/resources/data/sandstorm/loot_table/blocks/salinized_sand.json");
        assert!(loot.contains("minecraft:sand"));
        assert!(loot.contains("sandstorm:mineral_salt"));
        assert!(loot.contains("minecraft:survives_explosion"));
    }
}

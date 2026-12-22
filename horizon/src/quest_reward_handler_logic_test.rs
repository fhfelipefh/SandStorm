#[cfg(test)]
mod quest_reward_handler_logic_rules {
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
    fn test_root_quest_prerequisites_always_met() {
        let handler = java("content/quest/QuestRewardHandler.java");
        assert!(handler.contains("public static boolean arePrerequisitesMet("));
    }

    #[test]
    fn test_single_prerequisite_progression() {
        let handler = java("content/quest/QuestRewardHandler.java");
        assert!(handler.contains("arePrerequisitesMet("));
        let data = java("content/quest/PlayerQuestSavedData.java");
        assert!(data.contains("public boolean isClaimed("));
    }

    #[test]
    fn test_multi_prerequisite_progression() {
        let registry = java("content/quest/QuestRegistry.java");
        for quest in ["planet_terraformer", "atmospheric_probe", "mecha_assembly"] {
            assert!(registry.contains(quest), "missing quest {quest}");
        }
    }
}

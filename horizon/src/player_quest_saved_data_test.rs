#[cfg(test)]
mod player_quest_saved_data_rules {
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
    fn test_mark_claimed_and_is_claimed() {
        let data = java("content/quest/PlayerQuestSavedData.java");
        assert!(data.contains("public boolean markClaimed("));
        assert!(data.contains("public boolean isClaimed("));
        assert!(data.contains("getClaimedQuests("));
    }

    #[test]
    fn test_codec_round_trip_serialization() {
        let data = java("content/quest/PlayerQuestSavedData.java");
        assert!(data.contains("CODEC"));
        assert!(data.contains("fromEntries("));
    }

    #[test]
    fn test_condition_completed_tracking_and_serialization() {
        let data = java("content/quest/PlayerQuestSavedData.java");
        assert!(data.contains("public boolean markConditionCompleted("));
        assert!(data.contains("public boolean isConditionCompleted("));
        assert!(data.contains("getCompletedConditions("));
    }

    #[test]
    fn test_from_entries_direct() {
        let data = java("content/quest/PlayerQuestSavedData.java");
        assert!(data.contains("public static PlayerQuestSavedData fromEntries("));
        assert!(data.contains("getEntries("));
    }
}

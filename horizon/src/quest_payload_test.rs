#[cfg(test)]
mod quest_payload_rules {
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
    fn test_claim_quest_reward_payload_type_and_codec() {
        let payload = java("content/network/ClaimQuestRewardPayload.java");
        assert!(payload.contains("questId"));
        assert!(payload.contains("clientConditions"));
        assert!(payload.contains("STREAM_CODEC"));
        assert!(payload.contains("\"claim_quest_reward\""));
    }

    #[test]
    fn test_sync_player_quests_payload_type_and_codec() {
        let payload = java("content/network/SyncPlayerQuestsPayload.java");
        assert!(payload.contains("claimedQuestIds"));
        assert!(payload.contains("completedConditions"));
        assert!(payload.contains("STREAM_CODEC"));
        assert!(payload.contains("\"sync_player_quests\""));
    }
}

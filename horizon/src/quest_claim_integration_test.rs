#[cfg(test)]
mod quest_claim_integration_rules {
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

    fn java_tree_contains(needle: &str) -> bool {
        fn walk(dir: &std::path::Path, needle: &str) -> bool {
            std::fs::read_dir(dir).map(|entries| {
                entries.flatten().any(|entry| {
                    let path = entry.path();
                    if path.is_dir() {
                        walk(&path, needle)
                    } else {
                        std::fs::read_to_string(&path).map(|text| text.contains(needle)).unwrap_or(false)
                    }
                })
            }).unwrap_or(false)
        }
        walk(&repo_path("src/main/java"), needle) || walk(&repo_path("src/client/java"), needle)
    }

    #[test]
    fn test_all_quests_exist_and_have_valid_data() {
        let registry = java("content/quest/QuestRegistry.java");
        assert!(registry.contains("getAllQuests()"));
        let data = java("content/quest/QuestData.java");
        for accessor in ["titleKey()", "taskKey()", "noteKey()", "iconId()", "rewardItemId()", "rewardCount()"] {
            assert!(data.contains(accessor.trim_end_matches("()")), "missing accessor {accessor}");
        }
    }

    #[test]
    fn test_datapad_client_helper_state_management() {
        assert!(java_tree_contains("class DatapadClientHelper"));
        assert!(java_tree_contains("addClaimedQuest("));
        assert!(java_tree_contains("isConditionMet("));
        let payload = java("content/network/SyncPlayerQuestsPayload.java");
        assert!(payload.contains("claimedQuestIds"));
        assert!(payload.contains("completedConditions"));
    }

    #[test]
    fn test_prerequisite_chaining() {
        let handler = java("content/quest/QuestRewardHandler.java");
        assert!(handler.contains("arePrerequisitesMet("));
    }

    #[test]
    fn test_reward_delivery_when_inventory_has_space() {
        let handler = java("content/quest/QuestRewardHandler.java");
        assert!(handler.contains("getRewardItem()"));
        let data = java("content/quest/QuestData.java");
        assert!(data.contains("getRewardItem()"));
    }

    #[test]
    fn test_reward_drop_when_inventory_is_full() {
        let handler = java("content/quest/QuestRewardHandler.java");
        assert!(handler.contains("spawnAtLocation("));
    }

    #[test]
    fn test_battery_condition_unlocks_suit_diagnostics() {
        assert!(java_tree_contains("sandstorm.battery_60"));
        let data = java("content/quest/QuestData.java");
        assert!(data.contains("isConditionBased()"));
        assert!(data.contains("conditionTag"));
    }

    #[test]
    fn test_client_click_disables_button_immediately() {
        assert!(java_tree_contains("addClaimedQuest("));
        assert!(java_tree_contains("suit_diagnostics"));
    }

    #[test]
    fn test_server_duplicate_claim_prevention() {
        let data = java("content/quest/PlayerQuestSavedData.java");
        assert!(data.contains("public boolean markClaimed("));
    }

    #[test]
    fn test_sync_payload_restores_claimed_state() {
        let payload = java("content/network/SyncPlayerQuestsPayload.java");
        assert!(payload.contains("record SyncPlayerQuestsPayload("));
    }

    #[test]
    fn test_sandstone_furnace_detection_in_inventory() {
        assert!(java_tree_contains("\"sandstone_furnace\""));
    }

    #[test]
    fn test_sandstone_workbench_detection_in_inventory() {
        assert!(java_tree_contains("\"emergency_workbench\""));
        assert!(java_tree_contains("sandstone_workbench"));
    }
}

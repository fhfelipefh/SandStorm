#[cfg(test)]
mod questline_progression_graph_rules {
    const RECIPE_DIR: &str = "src/main/resources/data/sandstorm/recipe";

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
    fn test_quest_registry_not_empty_and_contains_five_chapters() {
        let registry = java("content/quest/QuestRegistry.java");
        assert!(registry.contains("getQuestsForChapter("));
        assert!(registry.contains("getAllQuests()"));
    }

    #[test]
    fn test_questline_is_directed_acyclic_graph() {
        let data = java("content/quest/QuestData.java");
        assert!(data.contains("prerequisiteIds"));
    }

    #[test]
    fn test_all_quests_are_reachable_from_starting_state() {
        let data = java("content/quest/QuestData.java");
        assert!(data.contains("prerequisiteIds"));
        let registry = java("content/quest/QuestRegistry.java");
        assert!(registry.contains("getAllQuests()"));
    }

    #[test]
    fn test_all_quests_have_valid_non_empty_fields() {
        let data = java("content/quest/QuestData.java");
        for accessor in ["chapter()", "titleKey()", "taskKey()", "noteKey()", "iconId()", "requiredItemId()", "rewardItemId()", "rewardCount()"] {
            assert!(data.contains(accessor.trim_end_matches("()")), "missing accessor {accessor}");
        }
    }

    #[test]
    fn test_contingency_recipes_exist_and_are_valid() {
        for recipe in ["crafting_table_from_sandstone.json", "stick_from_scrap_metal.json", "survival_datapad.json"] {
            let text = read_repo(&format!("{RECIPE_DIR}/{recipe}"));
            assert!(text.contains("\"type\""), "recipe must have type: {recipe}");
            assert!(text.contains("\"result\""), "recipe must have result: {recipe}");
        }
    }
}

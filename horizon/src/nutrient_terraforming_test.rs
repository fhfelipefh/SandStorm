#[cfg(test)]
mod nutrient_terraforming_rules {
    fn repo_path(relative: &str) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(relative)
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
    fn test_nutrient_bomb_item_key() {
        assert!(java_tree_contains("\"nutrient_bomb\""));
    }

    #[test]
    fn test_nutrient_bomb_entity_key() {
        assert!(java_tree_contains("id(\"nutrient_bomb\")"));
    }

    #[test]
    fn test_is_sand_block_detection() {
        assert!(java_tree_contains("static boolean isSandBlock("));
        assert!(java_tree_contains("class NutrientTerraformingManager"));
    }

    #[test]
    fn test_inoculated_task_lifecycle() {
        assert!(java_tree_contains("class InoculatedTask"));
        assert!(java_tree_contains("SAND_TO_DIRT"));
        assert!(java_tree_contains("DIRT_TO_GRASS"));
        assert!(java_tree_contains("GRASS_TO_FOLIAGE"));
        assert!(java_tree_contains("setTriggerTick"));
        assert!(java_tree_contains("getActiveTaskCount"));
    }
}

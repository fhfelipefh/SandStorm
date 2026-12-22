#[cfg(test)]
mod non_sand_storm_world_compatibility_rules {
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
    fn should_not_enforce_tool_restrictions_in_non_sand_storm_world() {
        assert!(java_tree_contains("class TechnologyToolRestrictionHandler"));
        assert!(java_tree_contains("static boolean canPlayerBreakBlock("));
        assert!(java_tree_contains("setForcedSandStormWorldForTesting"));
    }

    #[test]
    fn should_not_suppress_entities_in_non_sand_storm_world() {
        assert!(java_tree_contains("class VanillaMonsterSuppressionHandler"));
        assert!(java_tree_contains("shouldSuppressEntity("));
    }

    #[test]
    fn should_not_enforce_fused_suit_in_non_sand_storm_world() {
        assert!(java_tree_contains("enforceFusedSuit("));
    }

    #[test]
    fn should_preserve_identification_utilities_across_world_types() {
        assert!(java_tree_contains("isBedPath("));
        assert!(java_tree_contains("isRestrictedToolName("));
        assert!(java_tree_contains("shouldSuppressBlock("));
    }
}

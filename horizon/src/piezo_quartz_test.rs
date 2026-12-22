#[cfg(test)]
mod piezo_quartz_rules {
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
    fn test_piezo_quartz_block() {
        assert!(java_tree_contains("\"piezo_quartz_block\""));
    }

    #[test]
    fn test_budding_piezo_quartz() {
        assert!(java_tree_contains("\"budding_piezo_quartz\""));
    }

    #[test]
    fn test_piezo_quartz_cluster_properties() {
        assert!(java_tree_contains("\"piezo_quartz_cluster\""));
        assert!(java_tree_contains("class PiezoQuartzClusterBlock"));
        assert!(java_tree_contains("FACING = BlockStateProperties.FACING"));
        assert!(java_tree_contains("WATERLOGGED = BlockStateProperties.WATERLOGGED"));
    }

    #[test]
    fn test_item_keys() {
        for path in ["piezo_quartz_shard", "piezo_resonator", "pressurized_fossil_fluid_bucket"] {
            assert!(java_tree_contains(&format!("\"{path}\"")), "missing item id {path}");
        }
    }
}

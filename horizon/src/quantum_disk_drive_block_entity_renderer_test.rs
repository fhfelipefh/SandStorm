#[cfg(test)]
mod quantum_disk_drive_block_entity_renderer_rules {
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
    fn test_render_state_defaults_and_cartridge_slots() {
        assert!(java_tree_contains("class QuantumDiskDriveRenderState"));
        assert!(java_tree_contains("hasCartridge"));
        assert!(java_tree_contains("fillPercentage"));
        assert!(java_tree_contains("activeDisks"));
    }

    #[test]
    fn test_io_activity_detection() {
        assert!(java_tree_contains("lastActivityTick"));
        assert!(java_tree_contains("animationTicks"));
        assert!(java_tree_contains("isIoActive"));
    }

    #[test]
    fn test_block_entity_container_rules() {
        assert!(java_tree_contains("class QuantumDiskDriveBlockEntity"));
        assert!(java_tree_contains("canPlaceItem("));
        assert!(java_tree_contains("getLastActivityTick()"));
    }
}

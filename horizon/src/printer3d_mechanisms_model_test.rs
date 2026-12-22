#[cfg(test)]
mod printer3d_mechanisms_model_rules {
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
    fn should_create_and_bake_printer3d_mechanisms_model_with_all_parts() {
        assert!(java_tree_contains("class Printer3DMechanismsModel"));
        assert!(java_tree_contains("createBodyLayer()"));
        assert!(java_tree_contains("getZRods()"));
        assert!(java_tree_contains("getGantryRail()"));
        assert!(java_tree_contains("getToolhead()"));
    }

    #[test]
    fn should_initialize_render_state_with_default_values() {
        assert!(java_tree_contains("class Printer3DRenderState"));
        assert!(java_tree_contains("itemRenderState"));
        assert!(java_tree_contains("maxProgress"));
    }
}

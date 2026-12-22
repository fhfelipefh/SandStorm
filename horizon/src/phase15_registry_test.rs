#[cfg(test)]
mod phase15_registry_rules {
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
    fn should_create_phase15_item_keys() {
        assert!(java_tree_contains("static ResourceKey<Item> itemKey("));
        for path in ["heavy_plasma_cannon", "orbital_survey_satellite", "titanium_chitin_composite", "kinetic_shield_generator"] {
            assert!(java_tree_contains(&format!("\"{path}\"")), "missing item id {path}");
        }
    }
}

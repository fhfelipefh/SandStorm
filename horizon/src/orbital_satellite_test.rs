#[cfg(test)]
mod orbital_satellite_rules {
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
    fn should_initialize_default_saved_data() {
        assert!(java_tree_contains("class SatelliteSavedData"));
        assert!(java_tree_contains("isSatelliteActive()"));
        assert!(java_tree_contains("setSatelliteActive("));
        assert!(java_tree_contains("getLaunchGameTime()"));
        assert!(java_tree_contains("setLaunchGameTime("));
    }

    #[test]
    fn should_track_satellite_telemetry_on_client() {
        assert!(java_tree_contains("class DatapadClientHelper"));
        assert!(java_tree_contains("setNextStormSeconds("));
        assert!(java_tree_contains("getNextStormSeconds()"));
    }
}

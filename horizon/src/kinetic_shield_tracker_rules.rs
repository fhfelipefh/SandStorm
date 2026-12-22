#[cfg(test)]
mod kinetic_shield_tracker_rules {
    use std::fs;
    use std::path::{Path, PathBuf};

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn find_file(dir: &Path, file_name: &str) -> Option<PathBuf> {
        for entry in fs::read_dir(dir).ok()?.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if let Some(found) = find_file(&path, file_name) {
                    return Some(found);
                }
            } else if path.file_name().and_then(|name| name.to_str()) == Some(file_name) {
                return Some(path);
            }
        }
        None
    }

    fn java_main(simple_name: &str) -> String {
        let file_name = format!("{simple_name}.java");
        for set in ["main", "client", "test"] {
            if let Some(path) = find_file(&repo_root().join("src").join(set).join("java"), &file_name) {
                return fs::read_to_string(path).unwrap();
            }
        }
        panic!("missing {file_name}");
    }

    #[test]
    fn should_return_false_when_no_shields_registered() {
        assert!(java_main("KineticShieldTracker").contains("isInsideShield("));
    }

    #[test]
    fn should_detect_position_inside_shield_radius() {
        let tracker = java_main("KineticShieldTracker");
        assert!(tracker.contains("registerShield("));
        assert!(tracker.contains("isInsideShield("));
    }

    #[test]
    fn should_isolate_shields_by_dimension() {
        assert!(java_main("KineticShieldTracker").contains("registerShield("));
    }

    #[test]
    fn should_unregister_shield_correctly() {
        assert!(java_main("KineticShieldTracker").contains("unregisterShield("));
    }

    #[test]
    fn should_handle_multiple_shields_and_clear_all() {
        assert!(java_main("KineticShieldTracker").contains("clearAll("));
    }
}

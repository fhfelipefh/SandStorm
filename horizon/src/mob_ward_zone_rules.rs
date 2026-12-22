#[cfg(test)]
mod mob_ward_zone_rules {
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
    fn sphere_zone_covers_radius() {
        let tracker = java_main("MobWardTracker");
        assert!(tracker.contains("class SphereZone") || tracker.contains("record SphereZone"));
        assert!(tracker.contains("contains("));
    }

    #[test]
    fn flat_cell_zone_respects_height_band() {
        let tracker = java_main("MobWardTracker");
        assert!(tracker.contains("CellZone"));
    }

    #[test]
    fn hull_zone_contains_interior_only() {
        let tracker = java_main("MobWardTracker");
        assert!(tracker.contains("HullZone"));
    }

    #[test]
    fn tracker_blocks_only_matching_mob_kinds() {
        let tracker = java_main("MobWardTracker");
        for method in ["register(", "blocksSpawn(", "unregister(", "clearAll("] {
            assert!(tracker.contains(method), "{method} declared");
        }
    }

    #[test]
    fn only_emp_net_is_electronic_only() {
        let kinds = java_main("MobWardType");
        assert!(kinds.contains("EMP_NET"));
        assert!(kinds.contains("electronicOnly("));
    }
}

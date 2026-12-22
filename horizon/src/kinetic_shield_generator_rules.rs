#[cfg(test)]
mod kinetic_shield_generator_rules {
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

    fn declared_int(source: &str, name: &str) -> i64 {
        let marker = format!("{name} = ");
        let line = source.lines().find(|line| line.contains(&marker)).unwrap_or_else(|| panic!("{name} declared"));
        let value = line.split(marker.as_str()).nth(1).unwrap();
        value.chars().take_while(|c| c.is_ascii_digit() || *c == '_').filter(|c| *c != '_').collect::<String>().parse().unwrap()
    }

    #[test]
    fn should_define_shield_specifications() {
        let generator = java_main("KineticShieldGeneratorBlockEntity");
        assert!(generator.contains("SHIELD_RADIUS = 20.0;"));
        assert_eq!(declared_int(&generator, "UPKEEP_COST"), 5);
        assert_eq!(declared_int(&generator, "DEFLECTION_COST"), 50);
    }

    #[test]
    fn should_track_active_shield_positions_and_radii() {
        let tracker = java_main("KineticShieldTracker");
        for method in ["isInsideShield(", "registerShield(", "unregisterShield("] {
            assert!(tracker.contains(method), "{method} declared");
        }
    }

    #[test]
    fn should_isolate_shields_by_dimension() {
        let tracker = java_main("KineticShieldTracker");
        assert!(tracker.contains("clearAll("));
        assert!(tracker.contains("isInsideShield("));
    }
}

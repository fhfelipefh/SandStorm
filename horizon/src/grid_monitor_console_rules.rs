#[cfg(test)]
mod grid_monitor_console_rules {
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

    fn join_halves(low: i64, high: i64) -> i64 {
        (low & 0xFFFF) | ((high & 0xFFFF) << 16)
    }

    #[test]
    fn test_block_and_entity_registration() {
        assert!(java_main("GridMonitorConsoleBlock").contains("FACING"));
        assert!(repo_root().join("src").join("main").join("resources").join("assets").join("sandstorm").join("blockstates").join("grid_monitor_console.json").exists());
    }

    #[test]
    fn test_menu_telemetry_data_synchronization() {
        let entity = java_main("GridMonitorConsoleBlockEntity");
        assert!(entity.contains("case 6 -> totalStoredEnergy & 0xFFFF;"));
        assert!(entity.contains("case 7 -> (totalStoredEnergy >> 16) & 0xFFFF;"));
        assert!(entity.contains("case 8 -> totalCapacity & 0xFFFF;"));
        assert!(entity.contains("case 9 -> (totalCapacity >> 16) & 0xFFFF;"));

        let menu = java_main("GridMonitorConsoleMenu");
        for accessor in ["getSolarCount(", "getSolarGenRate(", "getThermalCount(", "getRelayCount(", "getAccumulatorCount(", "getTotalStoredEnergy(", "getTotalCapacity(", "getGridStatus(", "getLocalCoverageCharge(", "stillValid("] {
            assert!(menu.contains(accessor), "{accessor} declared");
        }

        let stored: i64 = 450_000;
        let capacity: i64 = 1_000_000;
        assert_eq!(join_halves(stored & 0xFFFF, (stored >> 16) & 0xFFFF), stored);
        assert_eq!(join_halves(capacity & 0xFFFF, (capacity >> 16) & 0xFFFF), capacity);
    }
}

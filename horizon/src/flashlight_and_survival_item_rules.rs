#[cfg(test)]
mod flashlight_and_survival_item_rules {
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
    fn should_track_flashlight_state_server() {
        let state = java_main("FlashlightStateServer");
        for method in ["isActive(", "getMode(", "setFlashlight(", "setFlashlightMode(", "removePlayer("] {
            assert!(state.contains(method), "{method} declared");
        }
    }

    #[test]
    fn should_create_flashlight_toggle_payload() {
        let payload = java_main("FlashlightTogglePayload");
        assert!(payload.contains("FlashlightTogglePayload("));
        assert!(payload.contains("TYPE"));
    }
}

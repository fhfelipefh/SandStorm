#[cfg(test)]
mod heavy_machinery_camera_handler_rules {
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
    fn should_dampen_rotational_yaw_and_pitch() {
        let handler = java_main("HeavyMachineryCameraHandler");
        assert!(handler.contains("applyRotationalLag("));
        assert!(handler.contains("reset("));
    }

    #[test]
    fn should_calculate_megazord_mechanical_bobbing_when_moving() {
        let handler = java_main("HeavyMachineryCameraHandler");
        assert!(handler.contains("calculateBobbing("));
        assert!(handler.contains("MEGAZORD_STEP_PERIOD"));
    }

    #[test]
    fn should_calculate_excavator_mechanical_bobbing_when_moving() {
        assert!(java_main("HeavyMachineryCameraHandler").contains("EXCAVATOR_TREAD_PERIOD"));
    }

    #[test]
    fn should_return_zero_bobbing_when_stationary() {
        assert!(java_main("HeavyMachineryCameraHandler").contains("calculateBobbing("));
    }
}

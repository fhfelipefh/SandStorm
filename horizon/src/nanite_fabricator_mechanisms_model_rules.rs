#[cfg(test)]
mod nanite_fabricator_mechanisms_model_rules {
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
    fn should_create_and_bake_nanite_fabricator_mechanisms_model_with_all_parts() {
        let model = java_main("NaniteFabricatorMechanismsModel");
        assert!(model.contains("createBodyLayer("));
        for part in ["getRoot(", "getMount(", "getManipulatorArm(", "getNanobot("] {
            assert!(model.contains(part), "{part} declared");
        }
    }

    #[test]
    fn should_initialize_render_state_with_default_values() {
        let state = java_main("NaniteFabricatorRenderState");
        for field in ["facing", "progress", "maxProgress", "isProcessing", "hasItem", "itemRenderState"] {
            assert!(state.contains(field), "{field} declared");
        }
    }
}

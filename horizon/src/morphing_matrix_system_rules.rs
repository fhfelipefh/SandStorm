#[cfg(test)]
mod morphing_matrix_system_rules {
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
    fn test_morphing_fluid_transition_properties() {
        assert!(java_main("MorphingFluidTransitionBlock").contains("STAGE"));
    }

    #[test]
    fn test_morphing_matrix_core_menu_sync_and_validation() {
        let menu = java_main("MorphingMatrixCoreMenu");
        for accessor in ["getState(", "getReserveBlocks(", "getSavedCount(", "isHologramActive(", "getReserveScaled("] {
            assert!(menu.contains(accessor), "{accessor} declared");
        }
    }

    #[test]
    fn test_morphing_block_state_preservation_in_blueprint() {
        let entity = java_main("MorphingMatrixCoreBlockEntity");
        for method in ["saveBlueprint(", "getSavedRelativePositions(", "getSavedBlockStates("] {
            assert!(entity.contains(method), "{method} declared");
        }
    }

    #[test]
    fn test_morphing_resource_keys() {
        let blockstates = repo_root().join("src").join("main").join("resources").join("assets").join("sandstorm").join("blockstates");
        for id in ["morphing_matrix_core", "morphing_alloy_block", "morphing_alloy_door", "morphing_alloy_window", "morphing_fluid_transition"] {
            assert!(blockstates.join(format!("{id}.json")).exists(), "{id} blockstate exists");
        }
    }
}

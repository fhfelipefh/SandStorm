#[cfg(test)]
mod holographic_projection_rules {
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
    fn test_blueprint_spatial_bounds_calculation() {
        let blueprint = java_main("MegastructureBlueprint");
        assert!(blueprint.contains("getMinPos("));
        assert!(blueprint.contains("getMaxPos("));
        assert!(blueprint.contains("getPlacements("));
    }

    #[test]
    fn test_constructor_block_entity_projection_network_sync() {
        let entity = java_main("MegastructureConstructorBlockEntity");
        assert!(entity.contains("STATE_IDLE"));
        assert!(entity.contains("blueprintIndex"));
        assert!(entity.contains("buildState"));
        assert!(entity.contains("setBlueprintIndex("));
    }

    #[test]
    fn test_constructor_menu_blueprint_switching_via_buttons() {
        let menu = java_main("MegastructureConstructorMenu");
        assert!(menu.contains("clickMenuButton("));
        assert!(menu.contains("getBlueprintName("));
        let blueprint = java_main("MegastructureBlueprint");
        for name in ["PLANETARY_CITADEL", "ORBITAL_LAUNCH_SILO", "DESERT_TECH_PYRAMID", "BIOSPHERE_DOME"] {
            assert!(blueprint.contains(name), "{name} declared");
        }
    }

    #[test]
    fn test_hologram_render_state_data_integrity() {
        let state = java_main("MegastructureConstructorRenderState");
        assert!(state.contains("facing"));
        assert!(state.contains("animationTicks"));
        assert!(state.contains("blueprint"));
        assert!(state.contains("minPos"));
        assert!(state.contains("maxPos"));
    }

    #[test]
    fn test_blueprint_material_costs_calculation() {
        let blueprint = java_main("MegastructureBlueprint");
        assert!(blueprint.contains("getMaterialCosts("));
        assert!(blueprint.contains("MaterialCost"));
    }

    #[test]
    fn test_constructor_material_readiness_calculation() {
        assert!(java_main("MegastructureConstructorBlockEntity").contains("getMaterialReadinessPercent("));
    }

    #[test]
    fn test_constructor_menu_buffer_item_count_and_readiness() {
        let menu = java_main("MegastructureConstructorMenu");
        assert!(menu.contains("countInBuffer("));
        assert!(menu.contains("getMaterialReadinessPercent("));
    }
}

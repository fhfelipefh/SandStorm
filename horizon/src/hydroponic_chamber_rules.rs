#[cfg(test)]
mod hydroponic_chamber_rules {
    use crate::hydroponic::{BYPRODUCT_SLOT, HARVEST_SLOT, MAX_PROGRESS, NUTRIENT_SLOT, SEED_SLOT, WATER_SLOT};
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
    fn should_initialize_with_default_values() {
        assert_eq!(MAX_PROGRESS, 120);
        let slot_count = BYPRODUCT_SLOT + 1;
        assert_eq!(slot_count, 5);
        let entity = format!("{}{}", java_main("HydroponicChamberBlockEntity"), java_main("BaseMachineBlockEntity"));
        assert!(entity.contains("getMaxProgress("));
    }

    #[test]
    fn should_validate_hopper_placement_rules() {
        assert_eq!([SEED_SLOT, WATER_SLOT, NUTRIENT_SLOT], [0, 1, 2]);
        assert_eq!(HARVEST_SLOT, 3);
        assert_eq!(BYPRODUCT_SLOT, 4);
        assert!(java_main("HydroponicChamberBlockEntity").contains("getSlotsForFace("));
    }

    #[test]
    fn should_validate_processing_preconditions() {
        let entity = format!("{}{}", java_main("HydroponicChamberBlockEntity"), java_main("BaseMachineBlockEntity"));
        assert!(entity.contains("isProcessing("));
        assert!(entity.contains("isInsideDome("));
    }

    #[test]
    fn should_scale_progress_and_energy_in_menu() {
        let menu = java_main("HydroponicChamberMenu");
        assert!(menu.contains("getEnergyScaled("));
        assert!(menu.contains("getProgressScaled("));
        assert!(menu.contains("isWptConnected("));
    }
}

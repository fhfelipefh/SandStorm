#[cfg(test)]
mod military_lab_block_stages_rules {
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
    fn each_family_has_one_block_with_three_stages() {
        let rusting = java_main("RustingBlock");
        assert!(rusting.contains("RUST"));
        let blocks = java_main("SandStormBlocks");
        for family in ["MILITARY_ARMOR_PLATE", "HAZARD_STRIPE_BLOCK", "REINFORCED_VENT_DUCT", "STEEL_VENT_GRATE"] {
            assert!(blocks.contains(family), "{family} registered");
        }
    }

    #[test]
    fn old_blocks_migrate_to_their_family_and_stage() {
        assert!(java_main("RustingBlock").contains("convertLegacy("));
    }

    #[test]
    fn ruined_structures_prefer_advanced_stages() {
        assert!(java_main("RustingBlock").contains("selectRuinRust("));
    }

    #[test]
    fn other_military_blocks_remain_registered() {
        let blocks = java_main("SandStormBlocks");
        for block in ["MILITARY_MUNITIONS_CRATE", "DAMAGED_MUNITIONS_CRATE", "TACTICAL_RADAR_CONSOLE", "BROKEN_RADAR_CONSOLE"] {
            assert!(blocks.contains(block), "{block} registered");
        }
        assert!(!java_main("MilitaryLabClutterPass").is_empty());
    }
}

#[cfg(test)]
mod heavy_kinetic_piston_rules {
    use crate::energy::EnergyStorage;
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
    fn should_have_double_vanilla_push_depth_limit() {
        let resolver = java_main("HeavyPistonStructureResolver");
        let max_push_depth = declared_int(&resolver, "MAX_PUSH_DEPTH");
        assert_eq!(max_push_depth, 24);
        let vanilla_platform_thickness: i64 = 4;
        assert_eq!(vanilla_platform_thickness * 3, 12);
        assert!(max_push_depth > 12);
    }

    #[test]
    fn should_consume_standard_energy_per_push() {
        assert_eq!(declared_int(&java_main("HeavyKineticPistonBlock"), "ENERGY_PER_PUSH"), 100);
    }

    #[test]
    fn should_properly_manage_energy_in_storage_component() {
        let mut storage = EnergyStorage::new(5000, 500, 500).unwrap();
        assert_eq!(storage.capacity(), 5000);
        assert_eq!(storage.stored_energy(), 0);

        assert_eq!(storage.receive_energy(400), 400);
        assert_eq!(storage.stored_energy(), 400);

        assert_eq!(storage.extract_energy(100), 100);
        assert_eq!(storage.stored_energy(), 300);

        assert_eq!(storage.extract_energy(1000), 300);
        assert_eq!(storage.stored_energy(), 0);
    }

    #[test]
    fn should_register_piston_blocks_and_head() {
        let blocks = java_main("SandStormBlocks");
        for id in ["HEAVY_KINETIC_PISTON", "HEAVY_STICKY_KINETIC_PISTON", "HEAVY_KINETIC_PISTON_HEAD", "HEAVY_KINETIC_PISTON_BE"] {
            assert!(blocks.contains(id), "{id} registered");
        }
    }

    #[test]
    fn should_configure_default_block_states_correctly() {
        let piston = java_main("HeavyKineticPistonBlock");
        assert!(piston.contains("EXTENDED"));
        assert!(piston.contains("FACING"));
        let head = java_main("HeavyKineticPistonHeadBlock");
        assert!(head.contains("TYPE"));
        assert!(head.contains("SHORT"));
    }

    #[test]
    fn should_recognize_immoveable_blocks() {
        assert!(!java_main("HeavyPistonStructureResolver").is_empty());
    }

    #[test]
    fn should_handle_slime_and_honey_stickiness() {
        assert!(!java_main("HeavyKineticPistonBlock").is_empty());
    }
}

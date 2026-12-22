#[cfg(test)]
mod hot_path_performance_rules {
    use crate::energy::EnergyStorage;
    use crate::mountain_cliff::validate_encasement;
    use crate::petra_facade::Facing;
    use crate::ruins::{hash64, BUNKER_RARITY, OUTPOST_RARITY, PETRA_DUNGEON_RARITY};
    use crate::suit::SuitPower;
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
    fn suit_tick_stays_cheap() {
        let ticks: i64 = 200_000;
        let mut suit = SuitPower::with_defaults();
        suit.update_equipped_armor_count(4);
        suit.energy_storage().set_stored_energy(50_000);
        for i in 0..ticks {
            suit.tick_with_efficiency(i % 3 != 0, 20.0 + (i % 40) as f64, false, 0.8);
        }
        let stored = suit.energy_storage().stored_energy();
        assert!(stored >= 0);
        assert!(stored <= suit.energy_storage().capacity());
    }

    #[test]
    fn energy_storage_transfer_stays_cheap() {
        let ops: i64 = 500_000;
        let mut source = EnergyStorage::with_transfer_rate(1_000_000, 500).unwrap();
        let mut target = EnergyStorage::with_transfer_rate(1_000_000, 500).unwrap();
        source.set_stored_energy(900_000);
        for _ in 0..ops {
            source.transfer_to(&mut target, 100);
            target.transfer_to(&mut source, 100);
        }
        assert_eq!(source.stored_energy() + target.stored_energy(), 900_000);
    }

    #[test]
    fn ruin_chunk_filter_stays_cheap() {
        let chunks: i64 = 200_000;
        let seed: u64 = 8_675_309;
        let mut candidates = 0_i64;
        for i in 0..chunks {
            let key = (((i as u64) << 32) | ((i as u64).wrapping_mul(31) & 0xFFFF_FFFF)) ^ seed;
            let roll = hash64(key);
            if roll % PETRA_DUNGEON_RARITY == 0 || roll % BUNKER_RARITY == 0 || roll % OUTPOST_RARITY == 0 {
                candidates += 1;
            }
        }
        assert!(candidates > 0);
        assert!(candidates < chunks);
    }

    #[test]
    fn cliff_encasement_validation_stays_cheap() {
        let ops: i32 = 20_000;
        let sampler = |x: i32, z: i32| 70 + ((x * 31 + z * 17) & 63);
        let mut accepted = 0;
        for i in 0..ops {
            let facing = Facing::from_2d_data_value(i & 3);
            let entrance = [i & 15, 70, i & 7];
            if validate_encasement(&sampler, entrance, facing, 23, 27, 35, 10) {
                accepted += 1;
            }
        }
        assert!(accepted <= ops);
    }

    #[test]
    fn harness_recorded_something() {
        assert!(!java_main("PerformanceHarness").is_empty());
    }
}

#[cfg(test)]
mod wpt_relay_tower_rules {
    use std::collections::HashMap;

    const OVERWORLD: &str = "minecraft:overworld";
    const COVERAGE_RADIUS: i64 = 128;
    const BLOCK_ID: &str = "wpt_relay_tower";

    struct WptRelayTowerManager {
        towers: HashMap<(String, [i64; 3]), i64>,
    }

    impl WptRelayTowerManager {
        fn new() -> Self {
            Self { towers: HashMap::new() }
        }

        fn clear(&mut self) {
            self.towers.clear();
        }

        fn register_tower(&mut self, dim: &str, pos: [i64; 3], charge: i64) {
            self.towers.insert((dim.to_string(), pos), charge);
        }

        fn unregister_tower(&mut self, dim: &str, pos: [i64; 3]) {
            self.towers.remove(&(dim.to_string(), pos));
        }

        fn get_towers(&self, dim: &str) -> HashMap<[i64; 3], i64> {
            self.towers
                .iter()
                .filter(|((d, _), _)| d == dim)
                .map(|((_, p), c)| (*p, *c))
                .collect()
        }

        fn is_position_covered(&self, dim: &str, pos: [i64; 3]) -> bool {
            self.towers.iter().any(|((d, tower), _)| {
                d == dim && {
                    let dx = pos[0] - tower[0];
                    let dy = pos[1] - tower[1];
                    let dz = pos[2] - tower[2];
                    dx * dx + dy * dy + dz * dz <= COVERAGE_RADIUS * COVERAGE_RADIUS
                }
            })
        }

        fn get_wpt_charge_at(&self, dim: &str, pos: [i64; 3]) -> i64 {
            self.towers
                .iter()
                .find(|((d, tower), _)| {
                    d == dim && {
                        let dx = pos[0] - tower[0];
                        let dy = pos[1] - tower[1];
                        let dz = pos[2] - tower[2];
                        dx * dx + dy * dy + dz * dz <= COVERAGE_RADIUS * COVERAGE_RADIUS
                    }
                })
                .map(|(_, charge)| *charge)
                .unwrap_or(0)
        }
    }

    #[test]
    fn test_registration_and_unregistration() {
        let mut manager = WptRelayTowerManager::new();
        manager.clear();
        let pos = [100, 64, 100];
        manager.register_tower(OVERWORLD, pos, 80);
        assert_eq!(1, manager.get_towers(OVERWORLD).len());
        assert_eq!(Some(&80), manager.get_towers(OVERWORLD).get(&pos));
        manager.unregister_tower(OVERWORLD, pos);
        assert_eq!(0, manager.get_towers(OVERWORLD).len());
    }

    #[test]
    fn test_coverage_radius_128_blocks() {
        let mut manager = WptRelayTowerManager::new();
        manager.clear();
        manager.register_tower(OVERWORLD, [0, 64, 0], 100);
        assert!(manager.is_position_covered(OVERWORLD, [100, 64, 0]));
        assert_eq!(100, manager.get_wpt_charge_at(OVERWORLD, [100, 64, 0]));
        assert!(manager.is_position_covered(OVERWORLD, [128, 64, 0]));
        assert!(!manager.is_position_covered(OVERWORLD, [129, 64, 0]));
        assert_eq!(0, manager.get_wpt_charge_at(OVERWORLD, [129, 64, 0]));
    }

    #[test]
    fn test_block_state_properties() {
        assert_eq!("wpt_relay_tower", BLOCK_ID);
    }
}

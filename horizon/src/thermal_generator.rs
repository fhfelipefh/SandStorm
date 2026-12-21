use std::collections::HashMap;

pub const TICKS_PER_BUCKET: i32 = 4000;
pub const MAX_BURN_TICKS: i32 = 16000;

#[derive(Default)]
pub struct ThermalGeneratorManager {
    generators: HashMap<(String, [i32; 3]), i32>,
}

impl ThermalGeneratorManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.generators.clear();
    }

    pub fn register_generator(&mut self, dim: &str, pos: [i32; 3], initial_burn_time: i32) {
        self.generators.insert((dim.to_owned(), pos), initial_burn_time.max(0));
    }

    pub fn unregister_generator(&mut self, dim: &str, pos: [i32; 3]) {
        self.generators.remove(&(dim.to_owned(), pos));
    }

    pub fn add_fuel(&mut self, dim: &str, pos: [i32; 3], fuel_ticks: i32) -> i32 {
        let current = self.burn_time(dim, pos);
        let updated = (current + fuel_ticks).min(MAX_BURN_TICKS);
        self.generators.insert((dim.to_owned(), pos), updated);
        updated
    }

    pub fn burn_time(&self, dim: &str, pos: [i32; 3]) -> i32 {
        self.generators.get(&(dim.to_owned(), pos)).copied().unwrap_or(0)
    }
}

pub mod anomaly_radar {
    pub const COOLDOWN_TICKS: i32 = 20;
    pub const SCAN_RADIUS: f64 = 96.0;
}

#[cfg(test)]
mod thermal_generator_test {
    use super::*;

    const OVERWORLD: &str = "minecraft:overworld";

    #[test]
    fn test_fuel_addition_and_capacity() {
        let mut manager = ThermalGeneratorManager::new();
        let pos = [10, 64, 10];
        manager.register_generator(OVERWORLD, pos, 0);
        let after_one = manager.add_fuel(OVERWORLD, pos, TICKS_PER_BUCKET);
        assert_eq!(after_one, 4000);
        assert_eq!(manager.burn_time(OVERWORLD, pos), 4000);
        manager.add_fuel(OVERWORLD, pos, 20000);
        assert_eq!(manager.burn_time(OVERWORLD, pos), MAX_BURN_TICKS);
    }

    #[test]
    fn test_registration_and_unregistration() {
        let mut manager = ThermalGeneratorManager::new();
        let pos = [20, 64, 20];
        manager.register_generator(OVERWORLD, pos, 2000);
        assert_eq!(manager.burn_time(OVERWORLD, pos), 2000);
        manager.unregister_generator(OVERWORLD, pos);
        assert_eq!(manager.burn_time(OVERWORLD, pos), 0);
    }
}

#[cfg(test)]
mod anomaly_radar_item_test {
    use super::anomaly_radar::*;

    #[test]
    fn should_define_radar_specifications() {
        assert_eq!(COOLDOWN_TICKS, 20);
        assert!((SCAN_RADIUS - 96.0).abs() < 0.001);
    }
}

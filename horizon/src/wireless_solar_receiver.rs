use crate::energy::EnergyStorage;
use crate::wireless::WirelessCharger;

pub const TIER1_CAPACITY: i64 = 50_000;
pub const TIER2_CAPACITY: i64 = 100_000;
pub const TIER3_CAPACITY: i64 = 250_000;
pub const TIER4_CAPACITY: i64 = 500_000;
pub const TIER5_CAPACITY: i64 = 1_000_000;

pub fn capacity_for_tier(tier: i32) -> i64 {
    match tier {
        1 => TIER1_CAPACITY,
        2 => TIER2_CAPACITY,
        3 => TIER3_CAPACITY,
        4 => TIER4_CAPACITY,
        _ => TIER5_CAPACITY,
    }
}

pub struct SolarReceiver {
    tier: i32,
    pub storage: EnergyStorage,
    pub charger: WirelessCharger,
}

impl SolarReceiver {
    pub fn new(tier: i32) -> Self {
        let charger = WirelessCharger::new(tier);
        let capacity = capacity_for_tier(tier);
        let storage = EnergyStorage::new(capacity, charger.base_transfer_rate(), capacity).expect("receiver storage");
        Self { tier, storage, charger }
    }

    pub fn tier(&self) -> i32 {
        self.tier
    }
}

#[cfg(test)]
mod wireless_solar_receiver_block_entity_test {
    use super::*;

    fn check_tier(tier: i32, capacity: i64, radius: f64, rate: i64) {
        let be = SolarReceiver::new(tier);
        assert_eq!(be.tier(), tier);
        assert_eq!(be.storage.stored_energy(), 0);
        assert_eq!(be.storage.capacity(), capacity);
        assert_eq!(be.charger.base_radius(), radius);
        assert_eq!(be.charger.base_transfer_rate(), rate);
    }

    #[test]
    fn should_initialize_tier1_with_correct_defaults() {
        check_tier(1, TIER1_CAPACITY, 24.0, 50);
    }

    #[test]
    fn should_initialize_tier2_with_correct_defaults() {
        check_tier(2, TIER2_CAPACITY, 36.0, 100);
    }

    #[test]
    fn should_initialize_tier3_with_correct_defaults() {
        check_tier(3, TIER3_CAPACITY, 48.0, 200);
    }

    #[test]
    fn should_initialize_tier4_with_correct_defaults() {
        check_tier(4, TIER4_CAPACITY, 64.0, 400);
    }

    #[test]
    fn should_initialize_tier5_with_correct_defaults() {
        check_tier(5, TIER5_CAPACITY, 80.0, 800);
    }

    #[test]
    fn should_calculate_solar_harvesting_rates() {
        let charger = WirelessCharger::new(1);
        assert!(!charger.can_harvest_sunlight(false, true));
        assert!(!charger.can_harvest_sunlight(true, false));
        assert!(charger.can_harvest_sunlight(true, true));
        assert_eq!(charger.calculate_sun_factor(false, true, 0, 1.0), 0.0);
        assert_eq!(charger.calculate_sun_factor(true, false, 0, 1.0), 0.0);
        assert!((charger.calculate_sun_factor(true, true, 0, 1.0) - 1.0).abs() < 0.001);
        assert_eq!(charger.calculate_transfer_rate(true, true, 0, 1.0), 50);
        assert_eq!(charger.calculate_transfer_rate(true, true, 0, 0.5), 25);
    }

    #[test]
    fn should_manage_energy_storage_operations() {
        let mut be = SolarReceiver::new(1);
        assert_eq!(be.storage.receive_energy(50), 50);
        assert_eq!(be.storage.stored_energy(), 50);
        assert_eq!(be.storage.receive_energy(200), 50);
        assert_eq!(be.storage.stored_energy(), 100);
        assert_eq!(be.storage.extract_energy(60), 60);
        assert_eq!(be.storage.stored_energy(), 40);
    }
}

use crate::energy::EnergyStorage;
use crate::thermal::Thermal;

pub struct SuitPower {
    energy: EnergyStorage,
    thermal: Thermal,
    idle_consumption: i64,
    thermal_regulation_cost: i64,
    solar_recharge: i64,
    equipped_armor_count: i32,
}

impl SuitPower {
    pub fn new(capacity: i64, solar_recharge_rate: i64, idle_drain: i64, thermal_drain: i64) -> Self {
        Self {
            energy: EnergyStorage::new(capacity, solar_recharge_rate.max(500), idle_drain.max(thermal_drain) * 4).unwrap(),
            thermal: Thermal::new(37.0, 10.0, 50.0).unwrap(),
            idle_consumption: idle_drain.max(0),
            thermal_regulation_cost: thermal_drain.max(0),
            solar_recharge: solar_recharge_rate.max(0),
            equipped_armor_count: 0,
        }
    }

    pub fn with_defaults() -> Self {
        Self::new(100000, 5, 1, 1)
    }

    pub fn update_equipped_armor_count(&mut self, count: i32) {
        self.equipped_armor_count = count.clamp(0, 4);
    }

    pub fn is_full_suit_equipped(&self) -> bool {
        self.equipped_armor_count >= 4
    }

    pub fn energy_storage(&mut self) -> &mut EnergyStorage {
        &mut self.energy
    }

    pub fn thermal(&mut self) -> &mut Thermal {
        &mut self.thermal
    }

    pub fn equipped_armor_count(&self) -> i32 {
        self.equipped_armor_count
    }

    pub fn tick(&mut self, exposed_to_sunlight: bool, ambient: f64, underground: bool) {
        self.tick_with_efficiency(exposed_to_sunlight, ambient, underground, 1.0);
    }

    pub fn tick_with_efficiency(&mut self, exposed_to_sunlight: bool, ambient: f64, underground: bool, efficiency: f64) {
        if exposed_to_sunlight && !underground {
            let effective = (self.solar_recharge as f64 * efficiency.clamp(0.0, 1.0)).round() as i64;
            self.energy.receive_energy(effective);
        }
        if self.equipped_armor_count > 0 {
            self.energy.extract_energy(self.idle_consumption);
        }
        let mut target = ambient;
        let mut rate;
        if self.equipped_armor_count >= 4 && self.energy.stored_energy() > 0 {
            if self.thermal_regulation_cost > 0 {
                self.energy.extract_energy(self.thermal_regulation_cost);
            }
            target = self.thermal.optimal_temperature();
            rate = 0.05;
        } else {
            let insulation = self.calculate_insulation_factor();
            rate = (1.0 - insulation.clamp(0.0, 1.0)) * 0.015 + 0.008;
            if target > self.thermal.current_temperature() {
                rate = rate.max(0.04);
            }
        }
        let current = self.thermal.current_temperature();
        let diff = target - current;
        if diff.abs() > 0.001 {
            let step = diff.signum() * diff.abs().min(rate);
            self.thermal.set_current_temperature(current + step);
        }
    }

    pub fn calculate_insulation_factor(&self) -> f64 {
        f64::from(self.equipped_armor_count) * 0.22
    }

    pub fn has_life_support_active(&self) -> bool {
        self.is_full_suit_equipped() && self.energy.stored_energy() > 0 && self.thermal.is_safe()
    }
}

#[cfg(test)]
mod suit_power_component_test {
    use super::*;

    fn near(a: f64, b: f64) {
        assert!((a - b).abs() < 0.001, "{a} != {b}");
    }

    #[test]
    fn should_initialize_with_default_values() {
        let mut suit = SuitPower::with_defaults();
        assert_eq!(suit.energy_storage().capacity(), 100000);
        assert_eq!(suit.energy_storage().stored_energy(), 0);
        assert_eq!(suit.equipped_armor_count(), 0);
        assert!(!suit.is_full_suit_equipped());
        assert!(!suit.has_life_support_active());
    }

    #[test]
    fn should_track_full_suit_equipped() {
        let mut suit = SuitPower::with_defaults();
        suit.update_equipped_armor_count(3);
        assert!(!suit.is_full_suit_equipped());
        suit.update_equipped_armor_count(4);
        assert!(suit.is_full_suit_equipped());
    }

    #[test]
    fn should_recharge_from_sunlight_when_above_ground() {
        let mut suit = SuitPower::new(1000, 50, 5, 10);
        suit.tick(true, 37.0, false);
        assert_eq!(suit.energy_storage().stored_energy(), 50);
        suit.tick(true, 37.0, true);
        assert_eq!(suit.energy_storage().stored_energy(), 50);
    }

    #[test]
    fn should_consume_idle_energy_when_armor_equipped() {
        let mut suit = SuitPower::new(1000, 0, 10, 5);
        suit.energy_storage().set_stored_energy(100);
        suit.update_equipped_armor_count(2);
        suit.tick(false, 37.0, true);
        assert_eq!(suit.energy_storage().stored_energy(), 90);
    }

    #[test]
    fn should_regulate_temperature_when_extreme_and_has_energy() {
        let mut suit = SuitPower::new(1000, 0, 0, 10);
        suit.energy_storage().set_stored_energy(100);
        suit.update_equipped_armor_count(4);
        suit.thermal().set_current_temperature(55.0);
        suit.tick(false, 55.0, false);
        assert_eq!(suit.energy_storage().stored_energy(), 90);
        assert!(suit.thermal().current_temperature() < 55.0);
    }

    #[test]
    fn should_require_full_suit_and_energy_for_active_life_support() {
        let mut suit = SuitPower::new(1000, 0, 0, 0);
        suit.energy_storage().set_stored_energy(500);
        suit.update_equipped_armor_count(3);
        assert!(!suit.has_life_support_active());
        suit.update_equipped_armor_count(4);
        assert!(suit.has_life_support_active());
        suit.energy_storage().set_stored_energy(0);
        assert!(!suit.has_life_support_active());
    }

    #[test]
    fn should_scale_insulation_factor_with_armor_pieces() {
        let mut suit = SuitPower::with_defaults();
        suit.update_equipped_armor_count(0);
        near(suit.calculate_insulation_factor(), 0.0);
        suit.update_equipped_armor_count(4);
        near(suit.calculate_insulation_factor(), 0.88);
    }

    #[test]
    fn should_maintain_stable_temperature_when_battery_is_active() {
        let mut suit = SuitPower::new(1000, 5, 1, 1);
        suit.energy_storage().set_stored_energy(500);
        suit.update_equipped_armor_count(4);
        suit.tick(false, 48.0, false);
        near(suit.thermal().current_temperature(), 37.0);
        assert!(suit.energy_storage().stored_energy() < 500);
    }

    #[test]
    fn should_drift_temperature_when_battery_runs_out() {
        let mut suit = SuitPower::new(1000, 0, 0, 0);
        suit.energy_storage().set_stored_energy(0);
        suit.update_equipped_armor_count(4);
        suit.tick(false, 48.0, false);
        assert!(suit.thermal().current_temperature() > 37.0);
    }
}

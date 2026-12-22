use crate::chip::ExoSuitChip;
use crate::energy::EnergyStorage;
use std::collections::BTreeSet;
use crate::thermal::Thermal;

pub const MAX_CAPACITY_TIER: i32 = 20;
pub const BASE_CAPACITY: i64 = 100000;

pub struct SuitPower {
    infinite_energy: bool,
    installed_chips: BTreeSet<ExoSuitChip>,
    capacity_tier: i32,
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
            infinite_energy: false,
            installed_chips: BTreeSet::new(),
            capacity_tier: 0,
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

    pub fn set_infinite_energy(&mut self, infinite: bool) {
        self.infinite_energy = infinite;
        if infinite {
            let capacity = self.energy.capacity();
            self.energy.set_stored_energy(capacity);
        }
    }

    pub fn is_infinite_energy(&self) -> bool {
        self.infinite_energy
    }

    pub fn consume_energy(&mut self, amount: i64) -> bool {
        if amount <= 0 || self.infinite_energy {
            return true;
        }
        let stored = self.energy.stored_energy();
        if stored >= amount {
            self.energy.set_stored_energy(stored - amount);
            return true;
        }
        false
    }

    pub fn set_capacity(&mut self, capacity: i64) {
        let _ = self.energy.set_capacity(capacity);
    }

    pub fn capacity_tier(&self) -> i32 {
        self.capacity_tier
    }

    pub fn set_capacity_tier(&mut self, tier: i32) {
        self.capacity_tier = tier.clamp(0, MAX_CAPACITY_TIER);
        let _ = self.energy.set_capacity(BASE_CAPACITY * (1_i64 << self.capacity_tier));
    }

    pub fn add_capacity_tier(&mut self) -> bool {
        if self.capacity_tier >= MAX_CAPACITY_TIER {
            return false;
        }
        self.set_capacity_tier(self.capacity_tier + 1);
        true
    }

    pub fn has_chip(&self, chip: ExoSuitChip) -> bool {
        self.installed_chips.contains(&chip)
    }

    pub fn find_incompatible_installed_chip(&self, chip: ExoSuitChip) -> Option<ExoSuitChip> {
        chip.incompatible_chip().filter(|incompatible| self.installed_chips.contains(incompatible))
    }

    pub fn install_chip(&mut self, chip: ExoSuitChip) -> bool {
        if let Some(incompatible) = self.find_incompatible_installed_chip(chip) {
            self.installed_chips.remove(&incompatible);
        }
        if self.installed_chips.len() >= 4 {
            return false;
        }
        self.installed_chips.insert(chip)
    }

    pub fn remove_chip(&mut self, chip: ExoSuitChip) -> bool {
        self.installed_chips.remove(&chip)
    }

    pub fn installed_chips(&self) -> &BTreeSet<ExoSuitChip> {
        &self.installed_chips
    }

    pub fn clear_chips(&mut self) {
        self.installed_chips.clear();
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
}

#[cfg(test)]
mod suit_extras {
    use super::*;

    #[test]
    fn chips_swap_incompatible_ones_and_cap_at_four() {
        let mut suit = SuitPower::with_defaults();
        assert!(suit.install_chip(ExoSuitChip::EvasiveReflexThruster));
        assert!(suit.install_chip(ExoSuitChip::AsymptoticInfinityBarrier));
        assert!(!suit.has_chip(ExoSuitChip::EvasiveReflexThruster));
        assert!(suit.install_chip(ExoSuitChip::SeismicSonar));
        assert!(suit.install_chip(ExoSuitChip::JetbootThruster));
        assert!(suit.install_chip(ExoSuitChip::GliderModule));
        assert!(!suit.install_chip(ExoSuitChip::OsmoticRecycler));
        assert!(suit.remove_chip(ExoSuitChip::GliderModule));
        suit.clear_chips();
        assert!(suit.installed_chips().is_empty());
    }

    #[test]
    fn capacity_tiers_double_the_capacity_up_to_the_cap() {
        let mut suit = SuitPower::with_defaults();
        assert!(suit.add_capacity_tier());
        assert_eq!(suit.energy_storage().capacity(), 200000);
        suit.set_capacity_tier(MAX_CAPACITY_TIER);
        assert_eq!(suit.capacity_tier(), 20);
        assert!(!suit.add_capacity_tier());
        assert_eq!(suit.energy_storage().capacity(), BASE_CAPACITY * (1 << 20));
    }

    #[test]
    fn infinite_energy_fills_the_battery_and_never_consumes() {
        let mut suit = SuitPower::new(1000, 0, 0, 0);
        assert!(!suit.consume_energy(10));
        suit.set_infinite_energy(true);
        assert!(suit.is_infinite_energy());
        assert_eq!(suit.energy_storage().stored_energy(), 1000);
        assert!(suit.consume_energy(5000));
        assert_eq!(suit.energy_storage().stored_energy(), 1000);
    }
}

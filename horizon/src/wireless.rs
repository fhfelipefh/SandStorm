pub struct WirelessCharger {
    tier: i32,
    base_radius: f64,
    base_transfer_rate: i64,
}

impl WirelessCharger {
    pub fn new(tier: i32) -> Self {
        let tier = tier.max(1);
        let (base_radius, base_transfer_rate) = match tier {
            1 => (24.0, 50),
            2 => (36.0, 100),
            3 => (48.0, 200),
            4 => (64.0, 400),
            _ => (80.0, 800),
        };
        Self { tier, base_radius, base_transfer_rate }
    }

    pub fn tier(&self) -> i32 {
        self.tier
    }

    pub fn base_radius(&self) -> f64 {
        self.base_radius
    }

    pub fn base_transfer_rate(&self) -> i64 {
        self.base_transfer_rate
    }

    pub fn can_harvest_sunlight(&self, can_see_sky: bool, is_day: bool) -> bool {
        can_see_sky && is_day
    }

    pub fn calculate_sun_factor(&self, can_see_sky: bool, is_day: bool, sky_darken: i32, weather: f64) -> f64 {
        if !self.can_harvest_sunlight(can_see_sky, is_day) {
            return 0.0;
        }
        let peak = (1.0 - f64::from(sky_darken.max(0)) / 15.0).clamp(0.2, 1.0);
        peak * weather.clamp(0.0, 1.0)
    }

    pub fn calculate_effective_radius(&self, can_see_sky: bool, is_day: bool, sky_darken: i32, weather: f64) -> f64 {
        let sun = self.calculate_sun_factor(can_see_sky, is_day, sky_darken, weather);
        if sun <= 0.0 {
            return 0.0;
        }
        self.base_radius * (0.6 + 0.4 * sun)
    }

    pub fn calculate_transfer_rate(&self, can_see_sky: bool, is_day: bool, sky_darken: i32, weather: f64) -> i64 {
        let sun = self.calculate_sun_factor(can_see_sky, is_day, sky_darken, weather);
        (self.base_transfer_rate as f64 * sun).round() as i64
    }

    pub fn charge_energy(&self, target: &mut crate::energy::EnergyStorage, amount: i64) -> i64 {
        if amount <= 0 {
            return 0;
        }
        target.receive_energy(amount)
    }
}

#[cfg(test)]
mod wireless_charger_component_test {
    use super::*;
    use crate::energy::EnergyStorage;

    fn near(a: f64, b: f64) {
        assert!((a - b).abs() < 0.001, "{a} != {b}");
    }

    #[test]
    fn should_initialize_with_correct_tier_properties() {
        let tier1 = WirelessCharger::new(1);
        assert_eq!(tier1.tier(), 1);
        near(tier1.base_radius(), 24.0);
        assert_eq!(tier1.base_transfer_rate(), 50);
        let tier2 = WirelessCharger::new(2);
        assert_eq!(tier2.tier(), 2);
        near(tier2.base_radius(), 36.0);
        assert_eq!(tier2.base_transfer_rate(), 100);
    }

    #[test]
    fn should_calculate_sun_factor_correctly() {
        let charger = WirelessCharger::new(1);
        assert!(!charger.can_harvest_sunlight(false, true));
        assert!(!charger.can_harvest_sunlight(true, false));
        assert!(charger.can_harvest_sunlight(true, true));
        near(charger.calculate_sun_factor(false, true, 0, 1.0), 0.0);
        near(charger.calculate_sun_factor(true, false, 0, 1.0), 0.0);
        near(charger.calculate_sun_factor(true, true, 0, 1.0), 1.0);
        near(charger.calculate_sun_factor(true, true, 0, 0.25), 0.25);
    }

    #[test]
    fn should_scale_effective_radius_with_sun_intensity() {
        let charger = WirelessCharger::new(1);
        near(charger.calculate_effective_radius(false, true, 0, 1.0), 0.0);
        near(charger.calculate_effective_radius(true, true, 0, 1.0), 24.0);
        let tier2 = WirelessCharger::new(2);
        near(tier2.calculate_effective_radius(true, true, 0, 1.0), 36.0);
    }

    #[test]
    fn should_charge_suit_directly() {
        let charger = WirelessCharger::new(1);
        let mut storage = EnergyStorage::with_transfer_rate(1000, 1000).unwrap();
        storage.set_stored_energy(0);
        assert_eq!(charger.charge_energy(&mut storage, 50), 50);
        assert_eq!(storage.stored_energy(), 50);
    }

    #[test]
    fn should_maintain_stable_temperature_when_battery_is_active() {
        let mut suit = crate::suit::SuitPower::new(1000, 5, 1, 1);
        suit.energy_storage().set_stored_energy(500);
        suit.update_equipped_armor_count(4);
        suit.tick(false, 48.0, false);
        near(suit.thermal().current_temperature(), 37.0);
        assert!(suit.energy_storage().stored_energy() < 500);
    }

    #[test]
    fn should_drift_temperature_when_battery_runs_out() {
        let mut suit = crate::suit::SuitPower::new(1000, 0, 0, 0);
        suit.energy_storage().set_stored_energy(0);
        suit.update_equipped_armor_count(4);
        suit.tick(false, 48.0, false);
        assert!(suit.thermal().current_temperature() > 37.0);
    }
}

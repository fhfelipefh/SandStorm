pub mod drone_dock {
    pub const DEFAULT_CAPACITY: i64 = 50000;
    pub const DEFAULT_TRANSFER_RATE: i64 = 500;
    pub const INITIAL_CHARGE: i64 = 25000;
}

pub mod assembly_bay {
    pub const DEFAULT_CAPACITY: i64 = 100000;
    pub const DEFAULT_TRANSFER_RATE: i64 = 1000;
    pub const INITIAL_CHARGE: i64 = 50000;
}

pub mod sonic_cannon {
    pub const COOLDOWN_TICKS: i32 = 25;
    pub const CANNON_RANGE: f64 = 24.0;
    pub const DAMAGE_AMOUNT: f32 = 20.0;
}

pub mod heavy_plasma_cannon {
    pub const COOLDOWN_TICKS: i32 = 18;
    pub const CANNON_RANGE: f64 = 72.0;
    pub const DAMAGE_AMOUNT: f32 = 32.0;
    pub const ENERGY_COST: i64 = 1800;
}

pub mod emp_blaster {
    pub const COOLDOWN_TICKS: i32 = 400;
    pub const EMP_RADIUS: f64 = 48.0;
    pub const PLAYER_BACKLASH_TICKS: i32 = 140;
    pub const MIN_PARALYSIS_TICKS: i32 = 1200;
    pub const MAX_PARALYSIS_TICKS: i32 = 2400;
}

pub mod atmospheric_analyzer {
    pub const COOLDOWN_TICKS: i32 = 20;
    pub const SCAN_RADIUS: f64 = 64.0;
}

#[cfg(test)]
mod drone_dock_block_test {
    use super::drone_dock::*;
    use crate::energy::EnergyStorage;

    #[test]
    fn should_define_standard_dock_specifications() {
        assert_eq!(DEFAULT_CAPACITY, 50000);
        assert_eq!(DEFAULT_TRANSFER_RATE, 500);
        assert_eq!(INITIAL_CHARGE, 25000);
        let mut storage = EnergyStorage::with_transfer_rate(DEFAULT_CAPACITY, DEFAULT_TRANSFER_RATE).unwrap();
        storage.set_stored_energy(INITIAL_CHARGE);
        assert_eq!(storage.stored_energy(), 25000);
        assert!(storage.has_energy(1000));
    }
}

#[cfg(test)]
mod assembly_bay_block_test {
    use super::assembly_bay::*;
    use crate::energy::EnergyStorage;

    #[test]
    fn should_define_assembly_bay_specifications() {
        assert_eq!(DEFAULT_CAPACITY, 100000);
        assert_eq!(DEFAULT_TRANSFER_RATE, 1000);
        assert_eq!(INITIAL_CHARGE, 50000);
        let mut storage = EnergyStorage::with_transfer_rate(DEFAULT_CAPACITY, DEFAULT_TRANSFER_RATE).unwrap();
        storage.set_stored_energy(INITIAL_CHARGE);
        assert_eq!(storage.stored_energy(), 50000);
        assert!(storage.has_energy(5000));
    }
}

#[cfg(test)]
mod sonic_cannon_item_test {
    use super::sonic_cannon::*;

    #[test]
    fn should_define_cannon_specifications() {
        assert_eq!(COOLDOWN_TICKS, 25);
        assert!((CANNON_RANGE - 24.0).abs() < 0.001);
        assert!((DAMAGE_AMOUNT - 20.0).abs() < 0.001);
    }
}

#[cfg(test)]
mod heavy_plasma_cannon_test {
    use super::heavy_plasma_cannon::*;
    use crate::suit::SuitPower;

    #[test]
    fn should_define_heavy_plasma_cannon_specifications() {
        assert_eq!(COOLDOWN_TICKS, 18);
        assert!((CANNON_RANGE - 72.0).abs() < 0.001);
        assert!((DAMAGE_AMOUNT - 32.0).abs() < 0.001);
        assert_eq!(ENERGY_COST, 1800);
    }

    #[test]
    fn should_consume_energy_when_suit_has_sufficient_power() {
        let mut power = SuitPower::with_defaults();
        power.energy_storage().set_stored_energy(5000);
        assert!(power.consume_energy(ENERGY_COST));
        assert_eq!(power.energy_storage().stored_energy(), 3200);
        assert!(power.consume_energy(ENERGY_COST));
        assert_eq!(power.energy_storage().stored_energy(), 1400);
        assert!(!power.consume_energy(ENERGY_COST));
        assert_eq!(power.energy_storage().stored_energy(), 1400);
    }
}

#[cfg(test)]
mod emp_blaster_item_test {
    use super::emp_blaster::*;

    #[test]
    fn should_define_emp_blaster_specifications() {
        assert_eq!(COOLDOWN_TICKS, 400);
        assert!((EMP_RADIUS - 48.0).abs() < 0.001);
        assert_eq!(PLAYER_BACKLASH_TICKS, 140);
        assert_eq!(MIN_PARALYSIS_TICKS, 1200);
        assert_eq!(MAX_PARALYSIS_TICKS, 2400);
    }
}

#[cfg(test)]
mod atmospheric_analyzer_item_test {
    use super::atmospheric_analyzer::*;

    #[test]
    fn should_define_analyzer_specifications() {
        assert_eq!(COOLDOWN_TICKS, 20);
        assert!((SCAN_RADIUS - 64.0).abs() < 0.001);
    }
}

pub struct FoodSpec {
    pub nutrition: i32,
    pub saturation: f32,
    pub can_always_eat: bool,
}

pub const BRACKISH_FOOD: FoodSpec = FoodSpec { nutrition: 1, saturation: 0.1, can_always_eat: true };
pub const POTABLE_FOOD: FoodSpec = FoodSpec { nutrition: 6, saturation: 8.0, can_always_eat: true };
pub const SPACE_RATION_FOOD: FoodSpec = FoodSpec { nutrition: 10, saturation: 15.0, can_always_eat: true };
pub const THUMPER_POWERED_PROPERTY: &str = "powered";

#[cfg(test)]
mod thumper_block_test {
    use super::*;

    #[test]
    fn should_define_powered_property() {
        assert_eq!(THUMPER_POWERED_PROPERTY, "powered");
    }
}

#[cfg(test)]
mod brackish_water_bottle_item_test {
    use super::*;

    #[test]
    fn should_have_low_nutrition_and_direct_edibility() {
        assert_eq!(BRACKISH_FOOD.nutrition, 1);
        assert!((BRACKISH_FOOD.saturation - 0.1).abs() < 0.001);
        assert!(BRACKISH_FOOD.can_always_eat);
    }
}

#[cfg(test)]
mod potable_water_bottle_item_test {
    use super::*;

    #[test]
    fn should_provide_hydration_and_nutrition() {
        assert_eq!(POTABLE_FOOD.nutrition, 6);
        assert!((POTABLE_FOOD.saturation - 8.0).abs() < 0.001);
        assert!(POTABLE_FOOD.can_always_eat);
    }
}

#[cfg(test)]
mod space_ration_item_test {
    use super::*;

    #[test]
    fn should_have_enhanced_nutrition_and_saturation() {
        assert_eq!(SPACE_RATION_FOOD.nutrition, 10);
        assert_eq!(SPACE_RATION_FOOD.saturation, 15.0);
        assert!(SPACE_RATION_FOOD.can_always_eat);
    }
}

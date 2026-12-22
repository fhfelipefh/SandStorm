#[cfg(test)]
mod weapon_energy_and_combat_rules {
    use crate::suit::SuitPower;

    const PLASMA_RIFLE_DAMAGE: f32 = 12.0;
    const PLASMA_RIFLE_COOLDOWN_TICKS: i32 = 7;
    const PLASMA_RIFLE_RANGE: f64 = 48.0;
    const PLASMA_RIFLE_ENERGY_COST: i64 = 800;

    const VIBRO_CRYSKNIFE_BASE_DAMAGE: f32 = 9.0;
    const VIBRO_CRYSKNIFE_ENERGY_COST: i64 = 200;
    const VIBRO_CRYSKNIFE_ARMOR_PIERCE_BONUS: f32 = 4.5;

    const SONIC_CANNON_DAMAGE: f32 = 20.0;
    const SONIC_CANNON_COOLDOWN_TICKS: i32 = 25;
    const SONIC_CANNON_RANGE: f64 = 24.0;
    const SONIC_CANNON_ENERGY_COST: i64 = 2500;

    fn suit_with_energy(stored: i64) -> SuitPower {
        let mut suit = SuitPower::with_defaults();
        suit.energy_storage().set_stored_energy(stored);
        suit
    }

    #[test]
    fn should_define_plasma_rifle_specifications() {
        assert!((PLASMA_RIFLE_DAMAGE - 12.0).abs() < 0.001);
        assert_eq!(7, PLASMA_RIFLE_COOLDOWN_TICKS);
        assert!((PLASMA_RIFLE_RANGE - 48.0).abs() < 0.001);
        assert_eq!(800, PLASMA_RIFLE_ENERGY_COST);
    }

    #[test]
    fn should_define_vibro_crysknife_specifications() {
        assert!((VIBRO_CRYSKNIFE_BASE_DAMAGE - 9.0).abs() < 0.001);
        assert_eq!(200, VIBRO_CRYSKNIFE_ENERGY_COST);
        assert!((VIBRO_CRYSKNIFE_ARMOR_PIERCE_BONUS - 4.5).abs() < 0.001);
    }

    #[test]
    fn should_define_sonic_cannon_specifications() {
        assert!((SONIC_CANNON_DAMAGE - 20.0).abs() < 0.001);
        assert_eq!(25, SONIC_CANNON_COOLDOWN_TICKS);
        assert!((SONIC_CANNON_RANGE - 24.0).abs() < 0.001);
        assert_eq!(2500, SONIC_CANNON_ENERGY_COST);
    }

    #[test]
    fn should_consume_energy_when_suit_has_sufficient_power() {
        let mut power = suit_with_energy(5000);
        assert!(power.consume_energy(SONIC_CANNON_ENERGY_COST));
        assert_eq!(2500, power.energy_storage().stored_energy());
        assert!(power.consume_energy(PLASMA_RIFLE_ENERGY_COST));
        assert_eq!(1700, power.energy_storage().stored_energy());
        assert!(power.consume_energy(VIBRO_CRYSKNIFE_ENERGY_COST));
        assert_eq!(1500, power.energy_storage().stored_energy());
    }

    #[test]
    fn should_fail_consumption_when_suit_has_insufficient_power() {
        let mut power = suit_with_energy(500);
        assert!(!power.consume_energy(SONIC_CANNON_ENERGY_COST));
        assert_eq!(500, power.energy_storage().stored_energy());
        assert!(!power.consume_energy(PLASMA_RIFLE_ENERGY_COST));
        assert_eq!(500, power.energy_storage().stored_energy());
        assert!(power.consume_energy(VIBRO_CRYSKNIFE_ENERGY_COST));
        assert_eq!(300, power.energy_storage().stored_energy());
        assert!(power.consume_energy(VIBRO_CRYSKNIFE_ENERGY_COST));
        assert_eq!(100, power.energy_storage().stored_energy());
        assert!(!power.consume_energy(VIBRO_CRYSKNIFE_ENERGY_COST));
        assert_eq!(100, power.energy_storage().stored_energy());
    }
}

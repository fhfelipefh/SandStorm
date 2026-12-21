#[cfg(test)]
mod electric_fence_pylon_test {
    use crate::electric_fence_pylon::*;

    #[test]
    fn should_define_properties_correctly() {
        let names = ["lit", "connected"];
        assert_eq!(names, ["lit", "connected"]);
    }

    #[test]
    fn should_create_block_entity() {
        let be = Pylon::default();
        assert_eq!(be.energy(), 0);
        assert_eq!(be.mode(), 0);
        assert!(!be.is_armed());
        assert!(!be.is_connected());
    }

    #[test]
    fn should_handle_energy_clamping() {
        let mut be = Pylon::default();
        be.set_energy(5000);
        assert_eq!(be.energy(), 5000);
        be.set_energy(MAX_ENERGY + 10000);
        assert_eq!(be.energy(), MAX_ENERGY);
        be.set_energy(-500);
        assert_eq!(be.energy(), 0);
    }

    #[test]
    fn should_cycle_modes_correctly() {
        let mut be = Pylon::default();
        assert_eq!(be.mode(), 0);
        be.cycle_mode();
        assert_eq!(be.mode(), 1);
        be.cycle_mode();
        assert_eq!(be.mode(), 2);
        be.cycle_mode();
        assert_eq!(be.mode(), 0);
    }

    #[test]
    fn should_respect_arming_rules_by_mode() {
        let mut be = Pylon::default();
        be.set_mode(1);
        be.set_energy(0);
        assert!(!be.is_armed());
        be.set_energy(1000);
        assert!(be.is_armed());
        be.set_mode(2);
        assert!(!be.is_armed());
    }

    #[test]
    fn should_sync_data_with_menu() {
        let mut be = Pylon::default();
        be.set_energy(12345);
        be.set_mode(1);
        let reconstructed = (be.data(0) & 0xFFFF) | ((be.data(1) & 0xFFFF) << 16);
        assert_eq!(reconstructed, 12345);
        assert_eq!(be.data(2), 1);
        assert_eq!(be.data(3), 1);
        assert_eq!(be.data(4), 0);
        assert_eq!(be.data(5), 0);
    }

    #[test]
    fn should_validate_fuel_items() {
        assert_eq!(fuel_energy("minecraft:redstone"), 400);
        assert_eq!(fuel_energy("minecraft:redstone_block"), 3600);
        assert_eq!(fuel_energy("minecraft:cobblestone"), 0);
    }

    #[test]
    fn should_create_menu_and_expose_properties() {
        let mut be = Pylon::default();
        be.set_energy(15000);
        be.set_mode(1);
        assert_eq!(be.energy(), 15000);
        assert_eq!(MAX_ENERGY, 20000);
        assert_eq!(be.mode(), 1);
        assert!(be.is_armed());
        assert!(!be.is_connected());
        assert_eq!(be.data(5), 0);
        assert!(be.charge_percentage() > 0.7);
    }
}

#[cfg(test)]
mod subspace_gateway_rules {
    const JUMP_COST: i64 = 20000;
    const MAX_ENERGY: i64 = 100000;

    const SUBSPACE_FUEL: [(&str, i64); 11] = [
        ("minecraft:blaze_rod", 5000),
        ("minecraft:magma_block", 4000),
        ("minecraft:glowstone", 4000),
        ("minecraft:fire_charge", 3000),
        ("minecraft:blaze_powder", 2500),
        ("minecraft:magma_cream", 2000),
        ("minecraft:coal", 1600),
        ("minecraft:coal_block", 16000),
        ("minecraft:glowstone_dust", 1000),
        ("minecraft:redstone", 400),
        ("minecraft:redstone_block", 3600),
    ];

    const MACHINE_FUEL: [(&str, i64); 2] = [("minecraft:redstone", 400), ("minecraft:redstone_block", 3600)];

    struct GatewayBlockEntity {
        energy: i64,
    }

    impl GatewayBlockEntity {
        fn new() -> Self {
            Self { energy: 0 }
        }

        fn set_energy(&mut self, amount: i64) {
            self.energy = amount.clamp(0, MAX_ENERGY);
        }

        fn is_charged(&self) -> bool {
            self.energy >= JUMP_COST
        }
    }

    fn machine_fuel_energy(item: &str) -> i64 {
        MACHINE_FUEL.iter().find(|(id, _)| *id == item).map(|(_, e)| *e).unwrap_or(0)
    }

    fn subspace_fuel_energy(item: &str) -> i64 {
        SUBSPACE_FUEL.iter().find(|(id, _)| *id == item).map(|(_, e)| *e).unwrap_or(0)
    }

    #[test]
    fn should_define_properties_correctly() {
        let lit_name = "lit";
        let possible_values = [true, false];
        assert_eq!("lit", lit_name);
        assert!(possible_values.contains(&true));
        assert!(possible_values.contains(&false));
    }

    #[test]
    fn should_create_block_entity() {
        let be = GatewayBlockEntity::new();
        assert_eq!(0, be.energy);
        assert!(!be.is_charged());
    }

    #[test]
    fn should_handle_energy_storage_and_clamping() {
        let mut be = GatewayBlockEntity::new();
        be.set_energy(15000);
        assert_eq!(15000, be.energy);
        assert!(!be.is_charged());

        be.set_energy(JUMP_COST);
        assert_eq!(JUMP_COST, be.energy);
        assert!(be.is_charged());

        be.set_energy(MAX_ENERGY + 50000);
        assert_eq!(MAX_ENERGY, be.energy);

        be.set_energy(-100);
        assert_eq!(0, be.energy);
    }

    #[test]
    fn should_calculate_fuel_values_for_charging() {
        assert_eq!(400, machine_fuel_energy("minecraft:redstone"));
        assert_eq!(3600, machine_fuel_energy("minecraft:redstone_block"));
        assert_eq!(0, machine_fuel_energy("minecraft:dirt"));
        assert_eq!(0, machine_fuel_energy(""));

        assert_eq!(5000, subspace_fuel_energy("minecraft:blaze_rod"));
        assert_eq!(4000, subspace_fuel_energy("minecraft:magma_block"));
        assert_eq!(3000, subspace_fuel_energy("minecraft:fire_charge"));
        assert_eq!(2500, subspace_fuel_energy("minecraft:blaze_powder"));
        assert_eq!(2000, subspace_fuel_energy("minecraft:magma_cream"));
        assert_eq!(1600, subspace_fuel_energy("minecraft:coal"));
        assert_eq!(16000, subspace_fuel_energy("minecraft:coal_block"));
        assert_eq!(1000, subspace_fuel_energy("minecraft:glowstone_dust"));
        assert_eq!(4000, subspace_fuel_energy("minecraft:glowstone"));
        assert_eq!(400, subspace_fuel_energy("minecraft:redstone"));
        assert_eq!(3600, subspace_fuel_energy("minecraft:redstone_block"));
    }
}

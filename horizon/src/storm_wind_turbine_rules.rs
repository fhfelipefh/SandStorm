#[cfg(test)]
mod storm_wind_turbine_rules {
    use crate::energy::EnergyStorage;

    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    enum Direction {
        North,
        South,
        East,
        West,
    }

    const TURBINE_MAX_EXTRACT: i64 = 250;
    const TURBINE_CAPACITY: i64 = 4000;

    struct StormWindTurbineModel {
        facing: Direction,
        energy: EnergyStorage,
        current_generation_rate: i64,
    }

    impl StormWindTurbineModel {
        fn new() -> Self {
            Self {
                facing: Direction::North,
                energy: EnergyStorage::new(TURBINE_CAPACITY, 0, TURBINE_MAX_EXTRACT).expect("valid capacity"),
                current_generation_rate: 0,
            }
        }
    }

    #[test]
    fn test_block_definition_and_facing() {
        let turbine = StormWindTurbineModel::new();
        assert_eq!(Direction::North, turbine.facing);
    }

    #[test]
    fn test_block_entity_initialization() {
        let turbine = StormWindTurbineModel::new();
        assert_eq!(0, turbine.energy.stored_energy());
        assert_eq!(TURBINE_CAPACITY, turbine.energy.capacity());
        assert_eq!(0, turbine.current_generation_rate);
    }

    #[test]
    fn test_energy_extraction_limits() {
        let mut turbine = StormWindTurbineModel::new();
        turbine.energy.set_stored_energy(1000);
        let extracted = turbine.energy.extract_energy(500);
        assert_eq!(TURBINE_MAX_EXTRACT, extracted);
        assert_eq!(750, turbine.energy.stored_energy());
    }
}

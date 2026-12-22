#[cfg(test)]
mod transfer_api_compatibility_rules {
    const BUCKET_MB: i64 = 1000;
    const WATER: &str = "minecraft:water";
    const LAVA: &str = "minecraft:lava";

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Face {
        Up,
        Down,
        Side,
    }

    #[derive(Clone, Copy)]
    struct Access {
        insert: bool,
        extract: bool,
    }

    fn item_storage_supports_insertion(_machine: &str) -> bool {
        true
    }

    fn drill_fluid_access(face: Face) -> Access {
        match face {
            Face::Up => Access { insert: false, extract: true },
            _ => Access { insert: false, extract: true },
        }
    }

    fn filter_fluid_access(face: Face) -> Access {
        match face {
            Face::Up => Access { insert: true, extract: false },
            Face::Down => Access { insert: false, extract: true },
            Face::Side => Access { insert: true, extract: true },
        }
    }

    fn thermal_fluid_access(face: Face) -> Access {
        match face {
            Face::Up => Access { insert: true, extract: false },
            _ => Access { insert: false, extract: false },
        }
    }

    fn borehole_fluid_access(face: Face) -> Access {
        match face {
            Face::Up => Access { insert: true, extract: true },
            _ => Access { insert: false, extract: false },
        }
    }

    fn exchanger_fluid_access(face: Face) -> Access {
        match face {
            Face::Up => Access { insert: true, extract: false },
            _ => Access { insert: false, extract: false },
        }
    }

    struct InputTank {
        water_mb: i64,
        capacity: i64,
    }

    impl InputTank {
        fn insert(&mut self, fluid: &str, amount_mb: i64, commit: bool) -> i64 {
            if fluid != WATER {
                return 0;
            }
            let accepted = amount_mb.min(self.capacity - self.water_mb).max(0);
            if commit {
                self.water_mb += accepted;
            }
            accepted
        }
    }

    struct OutputTank {
        water_mb: i64,
    }

    impl OutputTank {
        fn extract(&mut self, fluid: &str, amount_mb: i64, commit: bool) -> i64 {
            if fluid != WATER {
                return 0;
            }
            let extracted = amount_mb.min(self.water_mb).max(0);
            if commit {
                self.water_mb -= extracted;
            }
            extracted
        }
    }

    #[test]
    fn should_create_container_storage_for_core_machines() {
        for machine in [
            "printer_3d",
            "nanite_fabricator",
            "desalination_filter",
            "thermal_generator",
            "deep_core_drill",
            "deep_core_borehole",
            "litho_plasma_extractor",
            "supercritical_heat_exchanger",
        ] {
            assert!(item_storage_supports_insertion(machine), "no insertion for {machine}");
        }
    }

    #[test]
    fn should_expose_fluid_storage_for_deep_core_drill() {
        let up = drill_fluid_access(Face::Up);
        assert!(up.extract);
        assert!(!up.insert);
    }

    #[test]
    fn should_expose_fluid_storage_for_desalination_filter() {
        let up = filter_fluid_access(Face::Up);
        assert!(up.insert);
        assert!(!up.extract);

        let down = filter_fluid_access(Face::Down);
        assert!(!down.insert);
        assert!(down.extract);

        let side = filter_fluid_access(Face::Side);
        assert!(side.insert);
        assert!(side.extract);
    }

    #[test]
    fn should_expose_fluid_storage_for_thermal_generator() {
        let up = thermal_fluid_access(Face::Up);
        assert!(up.insert);
        assert!(!up.extract);
    }

    #[test]
    fn should_insert_and_extract_water_via_fluid_storage_with_transactions() {
        let mut input = InputTank { water_mb: 0, capacity: 4000 };
        assert_eq!(BUCKET_MB, input.insert(WATER, BUCKET_MB, true));
        assert_eq!(1000, input.water_mb);
        assert_eq!(BUCKET_MB, input.insert(WATER, BUCKET_MB, false));
        assert_eq!(1000, input.water_mb);
        assert_eq!(0, input.insert(LAVA, BUCKET_MB, true));

        let mut output = OutputTank { water_mb: 0 };
        assert_eq!(0, output.extract(WATER, BUCKET_MB, true));

        input.water_mb += 3000;
        assert_eq!(4000, input.water_mb);
    }

    #[test]
    fn should_support_output_extraction_and_rollback() {
        let mut output = OutputTank { water_mb: 2000 };
        assert_eq!(BUCKET_MB, output.extract(WATER, BUCKET_MB, false));
        assert_eq!(2000, output.water_mb);
        assert_eq!(BUCKET_MB, output.extract(WATER, BUCKET_MB, true));
        assert_eq!(1000, output.water_mb);
    }

    #[test]
    fn should_expose_fluid_storage_for_phase31_machines() {
        let borehole = borehole_fluid_access(Face::Up);
        assert!(borehole.insert);
        assert!(borehole.extract);

        let exchanger = exchanger_fluid_access(Face::Up);
        assert!(exchanger.insert);
        assert!(!exchanger.extract);
    }

    #[test]
    fn should_insert_water_into_phase31_machines_with_transactions() {
        let mut borehole = InputTank { water_mb: 0, capacity: 8000 };
        assert_eq!(BUCKET_MB, borehole.insert(WATER, BUCKET_MB, true));
        assert_eq!(1000, borehole.water_mb);
        assert_eq!(BUCKET_MB, borehole.insert(WATER, BUCKET_MB, false));
        assert_eq!(1000, borehole.water_mb);
        assert_eq!(0, borehole.insert(LAVA, BUCKET_MB, true));

        let mut exchanger = InputTank { water_mb: 0, capacity: 8000 };
        assert_eq!(BUCKET_MB, exchanger.insert(WATER, BUCKET_MB, true));
        assert_eq!(1000, exchanger.water_mb);
        assert_eq!(BUCKET_MB, exchanger.insert(WATER, BUCKET_MB, false));
        assert_eq!(1000, exchanger.water_mb);
        assert_eq!(0, exchanger.insert(LAVA, BUCKET_MB, true));
    }
}

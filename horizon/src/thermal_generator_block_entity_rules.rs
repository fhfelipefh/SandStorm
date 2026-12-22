#[cfg(test)]
mod thermal_generator_block_entity_rules {
    use crate::energy::EnergyStorage;
    use crate::thermal_generator::TICKS_PER_BUCKET;

    const MAX_LAVA_MB: i64 = 4000;
    const LAVA_MB_PER_BUCKET: i64 = 1000;
    const FLUID_DROPLETS_PER_BUCKET: i64 = 81000;
    const GENERATION_RATE: i64 = 60;
    const CAPACITY: i64 = 1000;

    struct ThermalGeneratorModel {
        slots: [Option<&'static str>; 2],
        lava_mb: i64,
        burn_time: i32,
        energy: EnergyStorage,
    }

    impl ThermalGeneratorModel {
        fn new() -> Self {
            Self {
                slots: [None, None],
                lava_mb: 0,
                burn_time: 0,
                energy: EnergyStorage::new(CAPACITY, GENERATION_RATE, GENERATION_RATE).expect("valid capacity"),
            }
        }

        fn container_size(&self) -> usize {
            self.slots.len()
        }

        fn is_empty(&self) -> bool {
            self.slots.iter().all(|s| s.is_none())
        }

        fn set_lava_amount(&mut self, amount: i64) {
            self.lava_mb = amount.clamp(0, MAX_LAVA_MB);
        }

        fn slots_for_face(face: &str) -> Vec<usize> {
            match face {
                "up" => vec![0],
                "down" => vec![1],
                _ => vec![1],
            }
        }

        fn can_place_through_face(&self, slot: usize, item: &str, face: &str) -> bool {
            face == "up" && slot == 0 && item == "minecraft:lava_bucket"
        }

        fn can_take_through_face(&self, slot: usize, item: &str, face: &str) -> bool {
            face == "down" && slot == 1 && item == "minecraft:bucket"
        }

        fn accepts_fluid(&self, fluid: &str) -> bool {
            fluid == "minecraft:lava"
        }

        fn insert_lava_droplets(&mut self, droplets: i64, commit: bool) -> i64 {
            let requested_mb = droplets * LAVA_MB_PER_BUCKET / FLUID_DROPLETS_PER_BUCKET;
            let accepted_mb = requested_mb.min(MAX_LAVA_MB - self.lava_mb).max(0);
            let accepted_droplets = accepted_mb * FLUID_DROPLETS_PER_BUCKET / LAVA_MB_PER_BUCKET;
            if commit {
                self.lava_mb += accepted_mb;
            }
            accepted_droplets
        }
    }

    #[test]
    fn should_initialize_with_default_values() {
        let be = ThermalGeneratorModel::new();
        assert_eq!(2, be.container_size());
        assert!(be.is_empty());
        assert_eq!(0, be.lava_mb);
        assert_eq!(0, be.burn_time);
        assert_eq!(4000, TICKS_PER_BUCKET);
        assert_eq!(0, be.energy.stored_energy());
        assert_eq!(CAPACITY, be.energy.capacity());
    }

    #[test]
    fn should_validate_hopper_and_slot_automation() {
        assert_eq!(vec![0], ThermalGeneratorModel::slots_for_face("up"));
        assert_eq!(vec![1], ThermalGeneratorModel::slots_for_face("down"));
        assert_eq!(vec![1], ThermalGeneratorModel::slots_for_face("north"));

        let be = ThermalGeneratorModel::new();
        assert!(be.can_place_through_face(0, "minecraft:lava_bucket", "up"));
        assert!(!be.can_place_through_face(0, "minecraft:water_bucket", "up"));
        assert!(!be.can_place_through_face(1, "minecraft:bucket", "up"));
        assert!(be.can_take_through_face(1, "minecraft:bucket", "down"));
        assert!(!be.can_take_through_face(0, "minecraft:lava_bucket", "down"));
    }

    #[test]
    fn should_manage_lava_buffer_and_clamping() {
        let mut be = ThermalGeneratorModel::new();
        be.set_lava_amount(1500);
        assert_eq!(1500, be.lava_mb);
        be.set_lava_amount(8000);
        assert_eq!(MAX_LAVA_MB, be.lava_mb);
        be.set_lava_amount(-500);
        assert_eq!(0, be.lava_mb);
    }

    #[test]
    fn should_insert_lava_via_fluid_storage_with_transactions() {
        let mut be = ThermalGeneratorModel::new();

        assert!(!be.accepts_fluid("minecraft:water"));
        assert!(be.accepts_fluid("minecraft:lava"));
        assert_eq!(0, be.lava_mb);

        let uncommitted = be.insert_lava_droplets(FLUID_DROPLETS_PER_BUCKET, false);
        assert_eq!(FLUID_DROPLETS_PER_BUCKET, uncommitted);
        assert_eq!(0, be.lava_mb);

        let committed = be.insert_lava_droplets(FLUID_DROPLETS_PER_BUCKET, true);
        assert_eq!(FLUID_DROPLETS_PER_BUCKET, committed);
        assert_eq!(1000, be.lava_mb);

        let capped = be.insert_lava_droplets(FLUID_DROPLETS_PER_BUCKET * 5, true);
        assert_eq!(FLUID_DROPLETS_PER_BUCKET * 3, capped);
        assert_eq!(4000, be.lava_mb);
    }

    #[test]
    fn should_handle_energy_buffering_and_extraction() {
        let mut be = ThermalGeneratorModel::new();
        be.burn_time = 200;
        assert_eq!(200, be.burn_time);

        let received = be.energy.receive_energy(GENERATION_RATE);
        assert_eq!(60, received);
        assert_eq!(60, be.energy.stored_energy());

        let extracted = be.energy.extract_energy(40);
        assert_eq!(40, extracted);
        assert_eq!(20, be.energy.stored_energy());
    }

    #[test]
    fn should_manage_item_slot_storage() {
        let mut be = ThermalGeneratorModel::new();
        be.slots[0] = Some("minecraft:lava_bucket");
        assert!(!be.is_empty());
        assert_eq!(Some("minecraft:lava_bucket"), be.slots[0]);

        let removed = be.slots[0].take();
        assert_eq!(Some("minecraft:lava_bucket"), removed);
        assert!(be.is_empty());

        be.slots[1] = Some("minecraft:bucket");
        be.slots = [None, None];
        assert!(be.is_empty());
    }
}

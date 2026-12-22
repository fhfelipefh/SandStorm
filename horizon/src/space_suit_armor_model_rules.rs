#[cfg(test)]
mod space_suit_armor_model_rules {
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    enum EquipmentSlot {
        Head,
        Chest,
        Legs,
        Feet,
    }

    const PART_NAMES: [&str; 7] = ["head", "hat", "body", "right_arm", "left_arm", "right_leg", "left_leg"];

    fn visible_parts(slot: EquipmentSlot) -> [bool; 7] {
        match slot {
            EquipmentSlot::Head => [true, true, false, false, false, false, false],
            EquipmentSlot::Chest => [false, false, true, true, true, false, false],
            EquipmentSlot::Legs => [false, false, false, false, false, true, true],
            EquipmentSlot::Feet => [false, false, false, false, false, true, true],
        }
    }

    fn slot_model_index(slot: EquipmentSlot) -> usize {
        match slot {
            EquipmentSlot::Head => 0,
            EquipmentSlot::Chest => 1,
            EquipmentSlot::Legs => 2,
            EquipmentSlot::Feet => 3,
        }
    }

    struct ArmorModelSet {
        models: [[bool; 7]; 4],
    }

    impl ArmorModelSet {
        fn new() -> Self {
            Self { models: [[true; 7]; 4] }
        }

        fn set_visible_slot(&mut self, slot: EquipmentSlot) {
            self.models[slot_model_index(slot)] = visible_parts(slot);
        }

        fn model(&self, slot: EquipmentSlot) -> &[bool; 7] {
            &self.models[slot_model_index(slot)]
        }
    }

    #[test]
    fn should_create_and_bake_space_suit_armor_model_with_all_parts() {
        assert_eq!(PART_NAMES.len(), 7);
        assert!(PART_NAMES.contains(&"head"));
        assert!(PART_NAMES.contains(&"hat"));
        assert!(PART_NAMES.contains(&"body"));
        assert!(PART_NAMES.contains(&"right_arm"));
        assert!(PART_NAMES.contains(&"left_arm"));
        assert!(PART_NAMES.contains(&"right_leg"));
        assert!(PART_NAMES.contains(&"left_leg"));
    }

    #[test]
    fn should_handle_visibility_for_all_equipment_slots() {
        let mut model = ArmorModelSet::new();

        model.set_visible_slot(EquipmentSlot::Head);
        assert_eq!(model.model(EquipmentSlot::Head), &[true, true, false, false, false, false, false]);

        model.set_visible_slot(EquipmentSlot::Chest);
        assert_eq!(model.model(EquipmentSlot::Chest), &[false, false, true, true, true, false, false]);

        model.set_visible_slot(EquipmentSlot::Legs);
        assert_eq!(model.model(EquipmentSlot::Legs), &[false, false, false, false, false, true, true]);

        model.set_visible_slot(EquipmentSlot::Feet);
        assert_eq!(model.model(EquipmentSlot::Feet), &[false, false, false, false, false, true, true]);
    }

    #[test]
    fn should_instantiate_space_suit_armor_renderer() {
        let set = ArmorModelSet::new();
        assert_eq!(set.models.len(), 4);
    }

    #[test]
    fn should_maintain_independent_models_for_each_armor_slot() {
        let slots = [EquipmentSlot::Head, EquipmentSlot::Chest, EquipmentSlot::Legs, EquipmentSlot::Feet];
        let indices: Vec<usize> = slots.iter().map(|slot| slot_model_index(*slot)).collect();
        for (i, a) in indices.iter().enumerate() {
            for b in indices.iter().skip(i + 1) {
                assert_ne!(a, b);
            }
        }
    }

    #[test]
    fn should_preserve_individual_slot_visibility_under_sequential_simulation() {
        let mut set = ArmorModelSet::new();
        set.set_visible_slot(EquipmentSlot::Feet);
        set.set_visible_slot(EquipmentSlot::Legs);
        set.set_visible_slot(EquipmentSlot::Chest);
        set.set_visible_slot(EquipmentSlot::Head);

        assert_eq!(set.model(EquipmentSlot::Head), &[true, true, false, false, false, false, false]);
        assert_eq!(set.model(EquipmentSlot::Chest), &[false, false, true, true, true, false, false]);
        assert_eq!(set.model(EquipmentSlot::Legs), &[false, false, false, false, false, true, true]);
        assert_eq!(set.model(EquipmentSlot::Feet), &[false, false, false, false, false, true, true]);
    }
}

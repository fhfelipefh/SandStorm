#[cfg(test)]
mod combat_rebalance_and_modules_test {
    use crate::chip::ExoSuitChip;
    use crate::suit::SuitPower;

    #[test]
    fn test_suit_capacity_scaling() {
        let mut suit = SuitPower::with_defaults();
        assert_eq!(suit.capacity_tier(), 0);
        assert_eq!(suit.energy_storage().capacity(), 100000);
        for (tier, capacity) in [(1, 200000), (2, 400000), (3, 800000)] {
            suit.set_capacity_tier(tier);
            assert_eq!(suit.capacity_tier(), tier);
            assert_eq!(suit.energy_storage().capacity(), capacity);
        }
        suit.set_capacity_tier(20);
        assert_eq!(suit.capacity_tier(), 20);
        assert!(!suit.add_capacity_tier());
    }

    #[test]
    fn test_evasive_reflex_thruster_enum() {
        let chip = ExoSuitChip::EvasiveReflexThruster;
        assert_eq!(chip.id(), "tactical_dodge_module");
    }
}

#[cfg(test)]
mod dew_condenser_block_rules {
    use crate::dew_condenser::{DewCondenser, MAX_WATER};

    #[test]
    fn should_define_properties_correctly() {
        let levels: std::collections::BTreeSet<i32> = (0..=MAX_WATER).map(|w| DewCondenser::new(w, 0).water_level()).collect();
        assert_eq!(levels.into_iter().collect::<Vec<_>>(), vec![0, 1, 2, 3]);
    }

    #[test]
    #[ignore = "no crate counterpart: useItemOn and useWithoutItem are Minecraft block interaction methods"]
    fn should_implement_interaction_methods() {}

    #[test]
    #[ignore = "no crate counterpart: loot table JSON lives in the Java resources, not the horizon crate"]
    fn should_have_loot_table_dropping_self() {}
}

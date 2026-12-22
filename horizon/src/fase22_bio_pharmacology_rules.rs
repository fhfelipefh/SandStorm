#[cfg(test)]
mod fase22_bio_pharmacology_rules {
    use std::path::{Path, PathBuf};

    const ITEMS: [&str; 8] = [
        "hypo_injector",
        "adrenal_stim",
        "biofoam_cartridge",
        "myomer_stim",
        "endothermic_serum",
        "grav_dampener_stim",
        "detox_ampoule",
        "stealth_nano_drape",
    ];

    fn horizon_path(relative: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
    }

    #[test]
    #[ignore = "no crate counterpart: PharmacologicalStimItem.StimType is a Java enum"]
    fn should_verify_all_stim_types_have_valid_ids() {}

    #[test]
    #[ignore = "no crate counterpart: PharmacologicalStimItem.STIM_FOOD needs the Minecraft FoodProperties runtime"]
    fn should_have_zero_nutrition_and_direct_consumption_for_stim_food() {}

    #[test]
    fn should_have_valid_assets_for_fase22_items() {
        for item in ITEMS {
            for path in [
                horizon_path(&format!("assets/sandstorm/items/{item}.json")),
                horizon_path(&format!("assets/sandstorm/models/item/{item}.json")),
                horizon_path(&format!("assets/sandstorm/textures/item/{item}.png")),
            ] {
                assert!(path.exists(), "missing: {}", path.display());
            }
        }
    }

    #[test]
    fn should_have_valid_crafting_recipes_for_fase22_items() {
        for item in ITEMS {
            let path = horizon_path(&format!("data/sandstorm/recipe/{item}.json"));
            assert!(path.exists(), "crafting recipe must exist: {}", path.display());
        }
    }

    #[test]
    #[ignore = "no crate counterpart: SandStormSoundEvents.HYPO_INJECTOR_USE needs the Minecraft registry runtime"]
    fn should_register_hypo_injector_use_sound_event() {}

    #[test]
    #[ignore = "no crate counterpart: HypoInjectorItem.countTotalStims and findStim need ItemStack runtime"]
    fn should_verify_empty_stack_stim_count_is_zero() {}
}

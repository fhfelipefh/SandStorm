#[cfg(test)]
mod fase23_molecular_modifier_rules {
    use crate::molecular::*;
    use std::path::{Path, PathBuf};

    const ITEMS: [&str; 13] = [
        "molecular_modifier",
        "vibro_resonator_module",
        "thermal_plasma_emitter",
        "kinetic_focus_module",
        "cavitation_frequency_core",
        "atomic_phase_disrupter",
        "spectrometric_sifter",
        "self_healing_nanite_matrix",
        "titanium_lattice_coating",
        "ballistic_dampener_mesh",
        "ablative_thermal_plating",
        "pneumatic_fall_dampers",
        "reactive_shock_plating",
    ];

    fn horizon_path(relative: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
    }

    #[test]
    #[ignore = "no crate counterpart: ResourceKey.create and SandStormMod.itemKey need the Minecraft registry runtime"]
    fn should_register_molecular_modifier_block_keys() {}

    #[test]
    fn should_verify_all_upgrade_types_have_valid_attributes() {
        for upgrade in UPGRADES.iter() {
            assert!(!upgrade.id.is_empty());
            assert!(!upgrade.enchantment.is_empty());
            assert!(upgrade.level >= 1);
            let item = format!("sandstorm:{}", upgrade.id);
            assert_eq!(upgrade_for_item(&item), Some(upgrade));
        }
    }

    #[test]
    fn should_have_twelve_upgrade_types() {
        assert_eq!(UPGRADES.len(), 12);
    }

    #[test]
    fn should_verify_category_applicability() {
        assert!(Category::Weapon.is_applicable_to(Some("minecraft:diamond_sword"), true));
        assert!(!Category::Weapon.is_applicable_to(Some("minecraft:diamond_pickaxe"), true));
        assert!(Category::Tool.is_applicable_to(Some("minecraft:diamond_pickaxe"), true));
        assert!(!Category::Tool.is_applicable_to(Some("minecraft:diamond_sword"), true));
        assert!(Category::Armor.is_applicable_to(Some("minecraft:iron_chestplate"), true));
        assert!(Category::Armor.is_applicable_to(Some("minecraft:iron_boots"), true));
        assert!(!Category::Armor.is_applicable_to(Some("minecraft:diamond_sword"), true));
        assert!(Category::Boots.is_applicable_to(Some("minecraft:iron_boots"), true));
        assert!(!Category::Boots.is_applicable_to(Some("minecraft:iron_chestplate"), true));
        assert!(Category::Universal.is_applicable_to(Some("minecraft:diamond_sword"), true));
        assert!(Category::Universal.is_applicable_to(Some("minecraft:diamond_pickaxe"), true));
        assert!(Category::Universal.is_applicable_to(Some("minecraft:iron_chestplate"), true));
        assert!(Category::Universal.is_applicable_to(Some("minecraft:iron_boots"), true));
    }

    #[test]
    fn should_initialize_molecular_modifier_block_entity_with_correct_slots_and_state() {
        assert_eq!(SLOT_COUNT, 7);
        assert!(!can_process(None, true, true, 0, &[None; 4]));
    }

    #[test]
    fn should_verify_slot_faces_and_automation_rules() {
        assert!(!can_place_through_face(SLOT_OUTPUT, "minecraft:iron_ingot", 0));
        assert!(can_take_through_face(SLOT_OUTPUT));
        assert!(!can_take_through_face(SLOT_TARGET));
    }

    #[test]
    fn should_verify_energy_and_can_process_conditions() {
        let modules: [Option<&str>; 4] = [None; 4];
        let sword = Some("minecraft:diamond_sword");
        assert!(!can_process(None, true, true, 0, &modules));
        assert!(!can_process(sword, true, true, 0, &modules));
        assert!(!can_process(sword, true, true, 1000, &modules));
        assert!(!can_process(sword, true, false, 1000, &modules));
    }

    #[test]
    #[ignore = "no crate counterpart: MolecularModifierMenu needs the Minecraft container and slot runtime"]
    fn should_instantiate_menu_and_verify_container_data() {}

    #[test]
    fn should_have_valid_assets_for_fase23_items() {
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
    fn should_have_valid_blockstate_and_model_for_molecular_modifier() {
        assert!(horizon_path("assets/sandstorm/blockstates/molecular_modifier.json").exists());
        assert!(horizon_path("assets/sandstorm/models/block/molecular_modifier.json").exists());
        assert!(horizon_path("data/sandstorm/loot_table/blocks/molecular_modifier.json").exists());
    }

    #[test]
    fn should_have_valid_crafting_recipes_for_fase23_items() {
        for item in ITEMS {
            let path = horizon_path(&format!("data/sandstorm/recipe/{item}.json"));
            assert!(path.exists(), "crafting recipe must exist: {}", path.display());
        }
    }
}

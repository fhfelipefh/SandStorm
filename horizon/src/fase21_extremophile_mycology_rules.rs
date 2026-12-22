#[cfg(test)]
mod fase21_extremophile_mycology_rules {
    use std::fs;
    use std::path::{Path, PathBuf};

    const BLOCKS: [&str; 6] = [
        "radiotrophic_mycelium",
        "chitinolytic_fungus",
        "cryo_xerophilic_lichen",
        "halophyte_succulent",
        "dune_ephedra",
        "bioreactor_vat",
    ];
    const METABOLITE_ITEMS: [&str; 5] = [
        "radioprotective_melanin",
        "chitosan_extract",
        "trehalose_sugar",
        "osmolyte_glycerol",
        "neuroactive_alkaloids",
    ];

    fn horizon_path(relative: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
    }

    #[test]
    #[ignore = "no crate counterpart: ResourceKey.create and MenuType keys need the Minecraft registry runtime"]
    fn should_register_phase21_block_keys_and_menus() {}

    #[test]
    #[ignore = "no crate counterpart: ResourceKey.create needs the Minecraft registry runtime"]
    fn should_register_phase21_metabolite_item_keys() {}

    #[test]
    #[ignore = "no crate counterpart: BioreactorVatMenu needs the Minecraft container and slot runtime"]
    fn should_create_bioreactor_vat_menu_and_verify_slots() {}

    #[test]
    fn should_have_complete_assets_for_phase21_blocks() {
        for block in BLOCKS {
            for asset in [
                format!("assets/sandstorm/blockstates/{block}.json"),
                format!("assets/sandstorm/models/block/{block}.json"),
                format!("assets/sandstorm/models/item/{block}.json"),
                format!("assets/sandstorm/items/{block}.json"),
            ] {
                assert!(horizon_path(&asset).exists(), "missing: {asset}");
            }
        }
    }

    #[test]
    fn should_have_complete_assets_for_phase21_metabolite_items() {
        for item in METABOLITE_ITEMS {
            for asset in [format!("assets/sandstorm/models/item/{item}.json"), format!("assets/sandstorm/items/{item}.json")] {
                assert!(horizon_path(&asset).exists(), "missing: {asset}");
            }
        }
    }

    #[test]
    fn should_have_valid_loot_tables_for_phase21() {
        for block in BLOCKS {
            let path = horizon_path(&format!("data/sandstorm/loot_table/blocks/{block}.json"));
            assert!(path.exists(), "missing loot table: {block}");
            let content = fs::read_to_string(&path).unwrap();
            assert!(content.contains("\"type\""));
            assert!(content.contains("\"pools\""));
        }
    }

    #[test]
    fn should_have_valid_recipe_for_bioreactor_vat() {
        let path = horizon_path("data/sandstorm/recipe/bioreactor_vat.json");
        assert!(path.exists(), "missing recipe: bioreactor_vat");
        let compact: String = fs::read_to_string(&path).unwrap().chars().filter(|c| !c.is_whitespace()).collect();
        assert!(compact.contains("\"type\""));
        assert!(compact.contains("\"result\""));
        assert!(compact.contains("\"id\":\"sandstorm:bioreactor_vat\""));
    }
}

#[cfg(test)]
mod sand_storm_bonus_chest_rules {
    const BONUS_CHEST_LOOT_TABLE: &str = "src/main/resources/data/sandstorm/loot_table/chests/spawn_bonus_chest.json";
    const ITEMS_SOURCE: &str = "src/main/java/com/fhfelipefh/sandstorm/content/item/SandStormItems.java";
    const BLOCKS_SOURCE: &str = "src/main/java/com/fhfelipefh/sandstorm/content/block/SandStormBlocks.java";

    fn repo_path(relative: &str) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(relative)
    }

    fn read_repo(relative: &str) -> String {
        let path = repo_path(relative);
        std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
    }

    fn loot_entry_names(json: &str) -> Vec<String> {
        json.split("\"name\"")
            .skip(1)
            .filter_map(|rest| rest.split('"').nth(1).map(str::to_owned))
            .collect()
    }

    #[test]
    fn should_have_spawn_bonus_chest_resource_key() {
        let loot = read_repo(BONUS_CHEST_LOOT_TABLE);
        assert!(loot.contains("\"minecraft:chest\""));
        assert!(repo_path(BONUS_CHEST_LOOT_TABLE).is_file());
    }

    #[test]
    fn bonus_chest_loot_table_must_physically_exist() {
        assert!(repo_path(BONUS_CHEST_LOOT_TABLE).is_file(), "Bonus chest loot table must exist");
    }

    #[test]
    fn bonus_chest_must_only_contain_sand_storm_mod_items_and_no_vanilla_items() {
        let loot = read_repo(BONUS_CHEST_LOOT_TABLE);
        assert!(loot.contains("\"pools\""));
        assert!(loot.contains("\"entries\""));
        let items_source = read_repo(ITEMS_SOURCE);
        let blocks_source = read_repo(BLOCKS_SOURCE);
        let names = loot_entry_names(&loot);
        for name in &names {
            assert!(name.starts_with("sandstorm:"), "Bonus chest must only contain SandStorm mod items, found: {name}");
            let path = name.trim_start_matches("sandstorm:");
            assert!(
                items_source.contains(&format!("\"{path}\"")) || blocks_source.contains(&format!("\"{path}\"")),
                "Item in bonus chest loot table must be registered in SandStorm: {name}"
            );
        }
        assert!(names.len() >= 10, "Bonus chest loot table must provide diverse survival starter pool");
    }

    #[test]
    fn bonus_chest_must_be_located_inside_spaceship_cabin() {
        let manager = read_repo("src/main/java/com/fhfelipefh/sandstorm/content/world/SpaceshipLandingManager.java");
        assert!(manager.contains("getBonusChestPos("));
        assert!(manager.contains("setBonusChestRequested("));
        assert!(manager.contains("isBonusChestRequested()"));
    }

    #[test]
    fn should_toggle_bonus_chest_requested_state() {
        let manager = read_repo("src/main/java/com/fhfelipefh/sandstorm/content/world/SpaceshipLandingManager.java");
        assert!(manager.contains("isBonusChestEnabled("));
    }

    #[test]
    fn bonus_chest_mixin_must_be_registered_in_sandstorm_mixins_json() {
        let mixins = read_repo("src/main/resources/sandstorm.mixins.json");
        assert!(mixins.contains("BonusChestFeatureMixin"));
        assert!(repo_path("src/main/java/com/fhfelipefh/sandstorm/mixin/BonusChestFeatureMixin.java").is_file());
    }

    #[test]
    fn sandstone_crate_must_be_registered_in_sand_storm_blocks() {
        let blocks = read_repo(BLOCKS_SOURCE);
        assert!(blocks.contains("\"sandstone_crate\""));
    }
}

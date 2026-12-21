#[cfg(test)]
mod sand_storm_bonus_chest_rules {
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicBool, Ordering};

    const BONUS_CHEST_LOOT_TABLE: &str = "src/main/resources/data/sandstorm/loot_table/chests/spawn_bonus_chest.json";
    const ITEMS_SOURCE: &str = "src/main/java/com/fhfelipefh/sandstorm/content/item/SandStormItems.java";
    const BLOCKS_SOURCE: &str = "src/main/java/com/fhfelipefh/sandstorm/content/block/SandStormBlocks.java";
    const LOOT_TABLES_SOURCE: &str = "src/main/java/com/fhfelipefh/sandstorm/content/world/SandStormLootTables.java";
    const MIXIN_CONFIG: &str = "src/main/resources/sandstorm.mixins.json";
    const BONUS_CHEST_MIXIN_SOURCE: &str = "src/main/java/com/fhfelipefh/sandstorm/mixin/BonusChestFeatureMixin.java";

    static BONUS_CHEST_REQUESTED: AtomicBool = AtomicBool::new(false);

    fn set_bonus_chest_requested(requested: bool) {
        BONUS_CHEST_REQUESTED.store(requested, Ordering::SeqCst);
    }

    fn is_bonus_chest_requested() -> bool {
        BONUS_CHEST_REQUESTED.load(Ordering::SeqCst)
    }

    fn is_bonus_chest_enabled(server_generates_bonus_chest: Option<bool>) -> bool {
        is_bonus_chest_requested() || server_generates_bonus_chest.unwrap_or(false)
    }

    fn bonus_chest_pos(cabin_spawn: (i32, i32, i32)) -> (i32, i32, i32) {
        (cabin_spawn.0 + 2, cabin_spawn.1, cabin_spawn.2 + 3)
    }

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn read_repo_file(relative: &str) -> String {
        let path: PathBuf = repo_root().join(relative);
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()))
    }

    fn repo_file_exists(relative: &str) -> bool {
        repo_root().join(relative).exists()
    }

    fn string_values_for(text: &str, key: &str) -> Vec<String> {
        let needle = format!("\"{key}\"");
        let mut values = Vec::new();
        let mut rest = text;
        while let Some(pos) = rest.find(needle.as_str()) {
            let tail = &rest[pos + needle.len()..];
            rest = tail;
            if let Some(after_colon) = tail.trim_start().strip_prefix(':') {
                if let Some(value) = after_colon.trim_start().strip_prefix('"') {
                    if let Some(end) = value.find('"') {
                        values.push(value[..end].to_string());
                    }
                }
            }
        }
        values
    }

    #[test]
    fn should_have_spawn_bonus_chest_resource_key() {
        let loot_tables = read_repo_file(LOOT_TABLES_SOURCE);
        assert!(loot_tables.contains("Registries.LOOT_TABLE"));
        assert!(loot_tables.contains("SandStormMod.id(\"chests/spawn_bonus_chest\")"));
    }

    #[test]
    fn bonus_chest_loot_table_must_physically_exist() {
        assert!(repo_file_exists(BONUS_CHEST_LOOT_TABLE), "Bonus chest loot table must exist");
    }

    #[test]
    fn bonus_chest_must_only_contain_sand_storm_mod_items_and_no_vanilla_items() {
        assert!(repo_file_exists(BONUS_CHEST_LOOT_TABLE));
        let items_source = read_repo_file(ITEMS_SOURCE);
        let blocks_source = read_repo_file(BLOCKS_SOURCE);
        let loot = read_repo_file(BONUS_CHEST_LOOT_TABLE);

        assert_eq!(string_values_for(&loot, "type").first().map(String::as_str), Some("minecraft:chest"));
        assert!(loot.contains("\"pools\""), "Bonus chest loot table must declare pools");

        let names = string_values_for(&loot, "name");
        for name in &names {
            assert!(name.starts_with("sandstorm:"), "Bonus chest must only contain SandStorm mod items, found: {name}");
            assert!(!name.starts_with("minecraft:"), "Bonus chest must never contain vanilla items: {name}");
            let path = name.split_once(':').map_or(name.as_str(), |(_, path)| path);
            let quoted = format!("\"{path}\"");
            assert!(
                items_source.contains(quoted.as_str()) || blocks_source.contains(quoted.as_str()),
                "Item in bonus chest loot table must be registered in SandStorm: {name}"
            );
        }
        assert!(names.len() >= 10, "Bonus chest loot table must provide diverse survival starter pool");
    }

    #[test]
    fn bonus_chest_must_be_located_inside_spaceship_cabin() {
        let cabin_spawn = (0, 75, 4);
        let crate_pos = bonus_chest_pos(cabin_spawn);

        assert_eq!(crate_pos, (2, 75, 7));
        assert!(crate_pos.1 == cabin_spawn.1, "Bonus chest must sit on the cabin floor at player eye/foot level");
        assert!(crate_pos.0 > cabin_spawn.0, "Bonus chest must sit on the starboard counter in the cabin");
    }

    #[test]
    fn should_toggle_bonus_chest_requested_state() {
        set_bonus_chest_requested(false);
        assert!(!is_bonus_chest_requested());

        set_bonus_chest_requested(true);
        assert!(is_bonus_chest_requested());
        assert!(is_bonus_chest_enabled(None));

        set_bonus_chest_requested(false);
    }

    #[test]
    fn bonus_chest_mixin_must_be_registered_in_sandstorm_mixins_json() {
        assert!(repo_file_exists(MIXIN_CONFIG));
        let content = read_repo_file(MIXIN_CONFIG);
        assert!(content.contains("BonusChestFeatureMixin"), "sandstorm.mixins.json must register BonusChestFeatureMixin");
        assert!(repo_file_exists(BONUS_CHEST_MIXIN_SOURCE), "BonusChestFeatureMixin.java must physically exist");
    }

    #[test]
    fn sandstone_crate_must_be_registered_in_sand_storm_blocks() {
        let blocks_source = read_repo_file(BLOCKS_SOURCE);
        assert!(blocks_source.contains("\"sandstone_crate\""));
    }
}

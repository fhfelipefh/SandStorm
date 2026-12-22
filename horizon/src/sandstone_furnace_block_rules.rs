#[cfg(test)]
mod sandstone_furnace_block_rules {
    use std::fs;
    use std::path::PathBuf;

    const JAVA: &str = "src/main/java/com/fhfelipefh/sandstorm";
    const RES: &str = "src/main/resources";

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn read(relative: &str) -> String {
        let path = repo_root().join(relative);
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    #[test]
    fn should_define_properties_correctly() {
        let source = read(&format!("{JAVA}/content/block/SandstoneFurnaceBlock.java"));
        assert!(source.contains("state.getValue(LIT)"));
        assert!(source.contains("state.getValue(FACING)"));
    }

    #[test]
    fn should_implement_interaction_methods() {
        let source = read(&format!("{JAVA}/content/block/SandstoneFurnaceBlock.java"));
        assert!(source.contains("InteractionResult useItemOn("));
        assert!(source.contains("InteractionResult useWithoutItem("));
    }

    #[test]
    fn should_have_loot_table_dropping_self() {
        let loot = read(&format!("{RES}/data/sandstorm/loot_table/blocks/sandstone_furnace.json"));
        assert!(loot.contains("sandstorm:sandstone_furnace"));
        assert!(loot.contains("minecraft:survives_explosion"));
    }

    #[test]
    fn should_have_valid_recipes() {
        let recipe = read(&format!("{RES}/data/sandstorm/recipe/sandstone_furnace.json"));
        assert!(recipe.contains("sandstorm:sandstone_furnace"));
    }
}

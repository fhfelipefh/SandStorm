#[cfg(test)]
mod sandstone_workbench_block_rules {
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
    fn should_extend_crafting_table_block_and_implement_interactivity() {
        let block = read(&format!("{JAVA}/content/block/SandstoneWorkbenchBlock.java"));
        assert!(block.contains("extends CraftingTableBlock"));
        assert!(block.contains("MenuProvider getMenuProvider("));
        assert!(block.contains("InteractionResult useWithoutItem("));
        assert!(block.contains("InteractionResult useItemOn("));
    }

    #[test]
    fn should_inherit_from_crafting_menu_and_override_still_valid() {
        let menu = read(&format!("{JAVA}/content/gui/SandstoneWorkbenchMenu.java"));
        assert!(menu.contains("extends CraftingMenu"));
        assert!(menu.contains("boolean stillValid(Player"));
    }

    #[test]
    fn should_have_block_loot_table_dropping_self() {
        let loot = read(&format!("{RES}/data/sandstorm/loot_table/blocks/sandstone_workbench.json"));
        assert!(loot.contains("sandstorm:sandstone_workbench"));
        assert!(loot.contains("minecraft:survives_explosion"));
    }
}

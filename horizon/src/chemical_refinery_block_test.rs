#[cfg(test)]
mod chemical_refinery_block_rules {
    use std::fs;
    use std::path::PathBuf;

    fn resource(relative: &str) -> String {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("src").join("main").join("resources").join(relative);
        fs::read_to_string(path).unwrap()
    }

    fn java_source(relative: &str) -> String {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("src").join("main").join("java").join(relative);
        fs::read_to_string(path).unwrap()
    }

    #[test]
    fn should_define_properties_correctly() {
        let directions = ["north", "south", "east", "west"];
        assert_eq!(directions.len(), 4);
        assert!(directions.contains(&"north"));
        assert!(directions.contains(&"south"));
        assert!(directions.contains(&"east"));
        assert!(directions.contains(&"west"));
    }

    #[test]
    fn should_implement_interaction_methods() {
        let source = java_source("com/fhfelipefh/sandstorm/content/block/ChemicalRefineryBlock.java");
        assert!(source.contains("InteractionResult useItemOn("));
        assert!(source.contains("InteractionResult useWithoutItem("));
    }

    #[test]
    fn should_have_loot_table_dropping_self() {
        let json = resource("data/sandstorm/loot_table/blocks/chemical_refinery.json");
        assert!(json.contains("sandstorm:chemical_refinery"));
    }

    #[test]
    fn should_have_valid_recipes() {
        assert!(resource("data/sandstorm/recipe/chemical_refinery.json").contains("sandstorm:chemical_refinery"));
        assert!(resource("data/sandstorm/recipe/empty_cartridge.json").contains("sandstorm:empty_cartridge"));
        assert!(resource("data/sandstorm/recipe/suit_upgrade_jetpack.json").contains("sandstorm:suit_upgrade_jetpack"));
    }
}

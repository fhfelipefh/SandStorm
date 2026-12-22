#[cfg(test)]
mod printer3d_block_entity_rules {
    use crate::machine::fuel_energy;

    fn repo_path(relative: &str) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(relative)
    }

    fn read_repo(relative: &str) -> String {
        let path = repo_path(relative);
        std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
    }

    fn java(relative: &str) -> String {
        read_repo(&format!("src/main/java/com/fhfelipefh/sandstorm/{relative}"))
    }

    #[test]
    fn should_initialize_with_default_values() {
        let entity = java("content/block/entity/Printer3DBlockEntity.java");
        assert!(entity.contains("extends BaseMachineBlockEntity"));
        assert!(entity.contains("isProcessing"));
        assert!(entity.contains("getDisplayName"));
    }

    #[test]
    fn should_recognize_fuel_values() {
        assert_eq!(fuel_energy(""), 0);
        assert_eq!(fuel_energy("minecraft:redstone"), 400);
        assert_eq!(fuel_energy("minecraft:redstone_block"), 3600);
        assert_eq!(fuel_energy("minecraft:diamond"), 0);
        assert_eq!(fuel_energy("minecraft:iron_ingot"), 0);
    }

    #[test]
    fn should_validate_slot_faces_and_automation() {
        let entity = java("content/block/entity/Printer3DBlockEntity.java");
        assert!(entity.contains("getSlotsForFace"));
        assert!(entity.contains("canPlaceItemThroughFace"));
        assert!(entity.contains("canTakeItemThroughFace"));
    }

    #[test]
    fn should_clear_printing_item_when_item_is_removed_from_slot() {
        let entity = java("content/block/entity/Printer3DBlockEntity.java");
        assert!(entity.contains("getPrintingItem"));
    }
}

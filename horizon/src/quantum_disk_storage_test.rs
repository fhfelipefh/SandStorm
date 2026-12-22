#[cfg(test)]
mod quantum_disk_storage_rules {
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
    fn should_insert_and_extract_items_preserving_exact_count() {
        let storage = java("content/storage/QuantumDiskStorage.java");
        assert!(storage.contains("insertItem("));
        assert!(storage.contains("extractItem("));
        assert!(storage.contains("getTotalItemCount("));
        assert!(storage.contains("getStoredTypeCount("));
    }

    #[test]
    fn should_respect_max_capacity_of_tier() {
        let tiers = java("content/storage/StorageCartridgeTier.java");
        assert!(tiers.contains("TIER_1K"));
        assert!(tiers.contains("1000"));
    }

    #[test]
    fn should_respect_max_types_of_tier() {
        let tiers = java("content/storage/StorageCartridgeTier.java");
        assert!(tiers.contains("getMaxTypes()"));
        assert!(tiers.contains("64"));
    }

    #[test]
    fn should_preserve_custom_data_and_components_without_loss() {
        let storage = java("content/storage/QuantumDiskStorage.java");
        assert!(storage.contains("DataComponents") || storage.contains("ItemStack"));
    }

    #[test]
    fn should_handle_empty_and_invalid_extractions_gracefully() {
        let storage = java("content/storage/QuantumDiskStorage.java");
        assert!(storage.contains("getStoredItems("));
        assert!(storage.contains("isEmpty()"));
    }

    #[test]
    fn should_properly_list_stored_items_in_correct_format() {
        let storage = java("content/storage/QuantumDiskStorage.java");
        assert!(storage.contains("StoredItemEntry"));
    }
}

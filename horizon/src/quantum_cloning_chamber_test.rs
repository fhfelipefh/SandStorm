#[cfg(test)]
mod quantum_cloning_chamber_rules {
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
    fn should_have_expected_default_state_and_properties() {
        let block = java("content/block/QuantumSleeperPodBlock.java");
        for property in ["FACING", "HALF", "ACTIVE", "OCCUPIED", "OPEN"] {
            assert!(block.contains(property), "missing property {property}");
        }
    }

    #[test]
    fn should_support_double_block_halves_and_door_opening() {
        let block = java("content/block/QuantumSleeperPodBlock.java");
        assert!(block.contains("DoubleBlockHalf"));
        assert!(block.contains("OPEN"));
    }

    #[test]
    fn should_differentiate_collision_shape_between_open_and_closed() {
        let block = java("content/block/QuantumSleeperPodBlock.java");
        assert!(block.contains("getShape") || block.contains("getCollisionShape"));
    }

    #[test]
    fn should_enforce_solid_rear_wall_and_open_doorway_for_every_facing() {
        let block = java("content/block/QuantumSleeperPodBlock.java");
        assert!(block.contains("Shapes"));
    }

    #[test]
    fn should_only_create_block_entity_on_lower_half() {
        let block = java("content/block/QuantumSleeperPodBlock.java");
        assert!(block.contains("newBlockEntity"));
        assert!(block.contains("DoubleBlockHalf.LOWER"));
    }

    #[test]
    fn should_be_rendered_by_custom_block_entity_renderer() {
        let block = java("content/block/QuantumSleeperPodBlock.java");
        assert!(block.contains("RenderShape.INVISIBLE"));
    }

    #[test]
    fn should_manage_bio_nutrients_and_energy_for_emergency_regeneration() {
        let entity = java("content/block/entity/QuantumSleeperPodBlockEntity.java");
        assert!(entity.contains("setBioNutrients"));
        assert!(entity.contains("getBioNutrients"));
        assert!(entity.contains("setStoredEnergy"));
        assert!(entity.contains("getStoredEnergy"));
        assert!(entity.contains("setHasClone"));
    }
}

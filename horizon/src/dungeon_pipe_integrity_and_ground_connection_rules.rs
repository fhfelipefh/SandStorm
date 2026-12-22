#[cfg(test)]
mod dungeon_pipe_integrity_and_ground_connection_rules {
    use std::fs;
    use std::path::{Path, PathBuf};

    fn java_path(relative: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(relative)
    }

    #[test]
    #[ignore = "no crate counterpart: FiberglassChemicalPipeBlock properties need Minecraft BlockState"]
    fn test_pipe_properties_and_initial_default_state() {}

    #[test]
    #[ignore = "no crate counterpart: BaseDungeonComponent.postProcessPipes needs a LevelAccessor runtime"]
    fn test_post_process_pipes_connects_adjacent_pipes_and_grounds_floating_risers() {}

    #[test]
    #[ignore = "no crate counterpart: ModularDungeonBuilder.connectDungeonPipes needs a LevelAccessor runtime"]
    fn test_modular_dungeon_builder_connect_dungeon_pipes_across_rooms() {}

    #[test]
    fn test_catalogs_enforce_pipe_post_processing_and_pod_completeness() {
        let base = "src/main/java/com/fhfelipefh/sandstorm/content/world/dungeon";

        let military = fs::read_to_string(java_path(&format!("{base}/MilitaryLabCatalog.java")))
            .expect("MilitaryLabCatalog.java must be readable");
        assert!(military.contains("postProcessPipes(level, origin, rotation, size)"));
        assert!(military.contains("DoubleBlockHalf.LOWER"));
        assert!(military.contains("DoubleBlockHalf.UPPER"));

        let excavation = fs::read_to_string(java_path(&format!("{base}/ExcavationHiveCatalog.java")))
            .expect("ExcavationHiveCatalog.java must be readable");
        assert!(excavation.contains("postProcessPipes(level, origin, rotation, size)"));

        let builder = fs::read_to_string(java_path(&format!("{base}/ModularDungeonBuilder.java")))
            .expect("ModularDungeonBuilder.java must be readable");
        assert!(builder.contains("connectDungeonPipes(level, origin, gridWidth, gridDepth, roomSize)"));
    }
}

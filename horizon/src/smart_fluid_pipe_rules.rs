#[cfg(test)]
mod smart_fluid_pipe_rules {
    use std::fs;
    use std::path::PathBuf;

    const JAVA: &str = "src/main/java/com/fhfelipefh/sandstorm";

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn read(relative: &str) -> String {
        let path = repo_root().join(relative);
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    #[test]
    fn test_directional_properties() {
        let registry = read(&format!("{JAVA}/content/block/SandStormBlocks.java"));
        assert!(registry.contains("\"smart_fluid_pipe\""));

        let block = read(&format!("{JAVA}/content/block/SmartFluidPipeBlock.java"));
        for property in ["NORTH", "SOUTH", "EAST", "WEST", "UP", "DOWN"] {
            assert!(block.contains(&format!("{property} =")), "{property}");
        }
    }

    #[test]
    fn test_property_map_mapping() {
        let block = read(&format!("{JAVA}/content/block/SmartFluidPipeBlock.java"));
        assert!(block.contains("PROPERTY_BY_DIRECTION"));
        for (direction, property) in [
            ("NORTH", "NORTH"),
            ("SOUTH", "SOUTH"),
            ("EAST", "EAST"),
            ("WEST", "WEST"),
            ("UP", "UP"),
            ("DOWN", "DOWN"),
        ] {
            assert!(block.contains(&format!("Direction.{direction}, {property}")), "{direction}");
        }
    }
}

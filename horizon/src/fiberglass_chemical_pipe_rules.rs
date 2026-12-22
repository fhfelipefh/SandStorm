#[cfg(test)]
mod fiberglass_chemical_pipe_rules {
    use std::fs;
    use std::path::{Path, PathBuf};

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn find_file(dir: &Path, file_name: &str) -> Option<PathBuf> {
        for entry in fs::read_dir(dir).ok()?.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if let Some(found) = find_file(&path, file_name) {
                    return Some(found);
                }
            } else if path.file_name().and_then(|name| name.to_str()) == Some(file_name) {
                return Some(path);
            }
        }
        None
    }

    fn java_main(simple_name: &str) -> String {
        let file_name = format!("{simple_name}.java");
        for set in ["main", "client", "test"] {
            if let Some(path) = find_file(&repo_root().join("src").join(set).join("java"), &file_name) {
                return fs::read_to_string(path).unwrap();
            }
        }
        panic!("missing {file_name}");
    }

    fn declared_int(source: &str, name: &str) -> i64 {
        let marker = format!("{name} = ");
        let line = source.lines().find(|line| line.contains(&marker)).unwrap_or_else(|| panic!("{name} declared"));
        let value = line.split(marker.as_str()).nth(1).unwrap();
        value.chars().take_while(|c| c.is_ascii_digit() || *c == '_').filter(|c| *c != '_').collect::<String>().parse().unwrap()
    }

    #[test]
    fn test_pipe_block_properties() {
        let block = java_main("FiberglassChemicalPipeBlock");
        for property in ["NORTH", "SOUTH", "EAST", "WEST", "UP", "DOWN"] {
            assert!(block.contains(&format!("{property} =")), "{property} property declared");
        }
        assert!(block.contains("PROPERTY_BY_DIRECTION"));
    }

    #[test]
    fn test_pipe_block_entity_constants_and_registration() {
        let entity = java_main("FiberglassChemicalPipeBlockEntity");
        assert!(entity.contains("PIPE_CAPACITY = FluidConstants.BUCKET;"));
        assert_eq!(declared_int(&entity, "TRANSFER_RATE"), 16200);
        let blocks = java_main("SandStormBlocks");
        assert!(blocks.contains("FIBERGLASS_CHEMICAL_PIPE"));
        assert!(blocks.contains("FIBERGLASS_CHEMICAL_PIPE_BE"));
    }
}

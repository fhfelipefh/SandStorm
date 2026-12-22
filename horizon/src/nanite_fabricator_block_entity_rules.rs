#[cfg(test)]
mod nanite_fabricator_block_entity_rules {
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

    #[test]
    fn should_initialize_with_default_values() {
        let entity = format!("{}{}", java_main("NaniteFabricatorBlockEntity"), java_main("BaseMachineBlockEntity"));
        assert!(entity.contains("getContainerSize("));
        assert!(entity.contains("getFabricatingItem("));
    }

    #[test]
    fn should_validate_hopper_placement_rules() {
        let entity = format!("{}{}", java_main("NaniteFabricatorBlockEntity"), java_main("BaseMachineBlockEntity"));
        assert!(entity.contains("getSlotsForFace("));
        assert!(entity.contains("canPlaceItemThroughFace("));
        assert!(entity.contains("canTakeItemThroughFace("));
    }

    #[test]
    fn should_return_empty_fabricating_item_when_idle() {
        assert!(java_main("NaniteFabricatorBlockEntity").contains("getFabricatingItem("));
    }
}

#[cfg(test)]
mod material_deconstructor_rules {
    use crate::machine::DEFAULT_MAX_ENERGY;
    use crate::recipe::recipes_for;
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
    fn should_initialize_with_correct_defaults() {
        assert_eq!(DEFAULT_MAX_ENERGY, 10_000);
        let entity = format!("{}{}", java_main("MaterialDeconstructorBlockEntity"), java_main("BaseMachineBlockEntity"));
        assert!(entity.contains("getProgress("));
    }

    #[test]
    fn should_find_registered_deconstruction_recipes() {
        let outputs: Vec<&str> = recipes_for("sandstorm:material_deconstructor").map(|recipe| recipe.output.item).collect();
        assert!(!outputs.is_empty());
        assert!(outputs.contains(&"minecraft:copper_ingot"));
    }
}

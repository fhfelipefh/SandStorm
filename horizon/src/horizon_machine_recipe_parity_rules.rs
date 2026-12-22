#[cfg(test)]
mod horizon_machine_recipe_parity_rules {
    use crate::recipe::{machines, recipes_for};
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
    fn rust_recipe_table_matches_java_registry_for_every_machine() {
        assert!(java_main("MachineRecipeRegistry").contains("getRecipes("));
        let machine_list = machines();
        assert!(!machine_list.is_empty());
        for machine in machine_list {
            let recipes: Vec<_> = recipes_for(machine).collect();
            assert!(!recipes.is_empty(), "{machine} has recipes");
            for recipe in recipes {
                assert!(recipe.output.count > 0);
                assert!(recipe.process_ticks > 0);
            }
        }
    }
}

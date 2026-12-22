#[cfg(test)]
mod molecular_cargo_capsule_rules {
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

    fn resource(relative: &str) -> PathBuf {
        repo_root().join("src").join("main").join("resources").join(relative)
    }

    #[test]
    fn test_item_resource_key_and_anti_nesting() {
        assert!(java_main("MolecularCargoCapsuleItem").contains("canFitInsideContainerItems("));
    }

    #[test]
    fn test_asset_integrity() {
        for file in [
            "assets/sandstorm/items/molecular_cargo_capsule.json",
            "assets/sandstorm/models/item/molecular_cargo_capsule.json",
            "assets/sandstorm/textures/item/molecular_cargo_capsule.png",
        ] {
            assert!(resource(file).exists(), "{file} exists");
        }
    }

    #[test]
    fn test_recipe_integrity() {
        let recipe = fs::read_to_string(resource("data/sandstorm/recipe/molecular_cargo_capsule.json")).unwrap();
        assert!(recipe.contains("minecraft:crafting_shaped"));
        assert!(recipe.contains("sandstorm:molecular_cargo_capsule"));
        for ingredient in [
            "sandstorm:titanium_chitin_composite",
            "sandstorm:flexible_biopolymer",
            "sandstorm:storage_housing",
            "sandstorm:sandstone_crate",
            "sandstorm:circuit_board",
            "sandstorm:pressure_seal",
        ] {
            assert!(recipe.contains(ingredient), "{ingredient} used");
        }
    }
}

#[cfg(test)]
mod fiberglass_spear_item_rules {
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
    fn should_register_fiberglass_spear_item_and_entity() {
        assert!(java_main("SandStormItems").contains("FIBERGLASS_SPEAR"));
        assert!(java_main("SandStormEntities").contains("FIBERGLASS_SPEAR"));
        let sounds = java_main("SandStormSoundEvents");
        assert!(sounds.contains("FIBERGLASS_SPEAR_THROW"));
        assert!(sounds.contains("FIBERGLASS_SPEAR_SHATTER"));
    }

    #[test]
    fn should_have_spear_animation_and_use_duration() {
        let spear = java_main("FiberglassSpearItem");
        assert!(spear.contains("ItemUseAnimation.SPEAR"));
        assert!(spear.replace('_', "").contains("72000"));
    }

    #[test]
    fn should_have_assets_and_recipe_files() {
        let files = [
            "assets/sandstorm/items/fiberglass_spear.json",
            "assets/sandstorm/models/item/fiberglass_spear.json",
            "assets/sandstorm/textures/item/fiberglass_spear.png",
            "data/sandstorm/recipe/fiberglass_spear.json",
            "assets/sandstorm/sounds/fiberglass_spear_throw.ogg",
            "assets/sandstorm/sounds/fiberglass_spear_shatter.ogg",
        ];
        for file in files {
            assert!(resource(file).exists(), "{file} exists");
        }
    }
}

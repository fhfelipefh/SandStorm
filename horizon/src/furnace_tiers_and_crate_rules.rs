#[cfg(test)]
mod furnace_tiers_and_crate_rules {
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

    fn resource(relative: &str) -> String {
        fs::read_to_string(repo_root().join("src").join("main").join("resources").join(relative)).unwrap()
    }

    #[test]
    fn should_define_resource_keys_correctly() {
        for id in ["sandstone_crate", "insulated_furnace", "steel_furnace"] {
            let path = repo_root().join("src").join("main").join("resources").join("data").join("sandstorm").join("recipe").join(format!("{id}.json"));
            assert!(path.exists(), "{id} recipe exists");
        }
    }

    #[test]
    fn should_implement_lid_block_entity_for_crate_animation() {
        assert!(java_main("SandstoneCrateBlockEntity").contains("LidBlockEntity"));
        let texture = repo_root().join("src").join("main").join("resources").join("assets").join("sandstorm").join("textures").join("entity").join("chest").join("sandstone_crate.png");
        assert!(texture.exists());
    }

    #[test]
    fn should_have_valid_desalination_recipe() {
        let json = resource("data/sandstorm/recipe/desalination_filter.json");
        assert!(json.contains("minecraft:bucket"));
        assert!(json.contains("#c:sandstones"));
    }

    #[test]
    fn should_have_brackish_aquifer_dropping_salt() {
        let loot = resource("data/sandstorm/loot_table/blocks/brackish_aquifer.json");
        assert!(loot.contains("sandstorm:mineral_salt"));
    }

    #[test]
    fn should_have_valid_crate_and_furnace_recipes() {
        assert!(resource("data/sandstorm/recipe/sandstone_crate.json").contains("sandstorm:sandstone_crate"));
        assert!(resource("data/sandstorm/recipe/insulated_furnace.json").contains("sandstorm:insulated_furnace"));
        assert!(resource("data/sandstorm/recipe/steel_furnace.json").contains("sandstorm:steel_furnace"));
    }
}

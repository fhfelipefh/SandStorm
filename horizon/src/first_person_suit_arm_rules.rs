#[cfg(test)]
mod first_person_suit_arm_rules {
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
    fn test_first_person_suit_arm_textures_and_parts() {
        let renderer = java_main("FirstPersonSuitArmRenderer");
        assert!(renderer.contains("space_suit.png"));
        assert!(renderer.contains("space_suit_glow.png"));
        for accessor in ["getBaseTexture(", "getGlowTexture(", "getRightArm(", "getLeftArm("] {
            assert!(renderer.contains(accessor), "{accessor} declared");
        }
    }

    #[test]
    fn test_first_person_suit_arm_mixin_registered() {
        let config = repo_root().join("src").join("client").join("resources").join("sandstorm.client.mixins.json");
        assert!(config.exists());
        let content = fs::read_to_string(config).unwrap();
        assert!(content.contains("FirstPersonSuitArmMixin"));
    }
}

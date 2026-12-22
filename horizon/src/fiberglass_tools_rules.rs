#[cfg(test)]
mod fiberglass_tools_rules {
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
    fn test_composite_recurve_bow_properties() {
        let items = java_main("SandStormItems");
        assert!(items.contains("COMPOSITE_RECURVE_BOW"));
    }

    #[test]
    fn test_sand_depth_probe_properties() {
        let items = java_main("SandStormItems");
        assert!(items.contains("SAND_DEPTH_PROBE"));
    }

    #[test]
    fn test_fiberglass_turbine_blade_item() {
        let items = java_main("SandStormItems");
        assert!(items.contains("FIBERGLASS_TURBINE_BLADE"));
    }
}

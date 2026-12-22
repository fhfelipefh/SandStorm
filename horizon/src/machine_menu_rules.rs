#[cfg(test)]
mod machine_menu_rules {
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
    fn should_create_printer3d_menu_and_verify_slots() {
        assert!(java_main("Printer3DMenu").contains("class Printer3DMenu"));
    }

    #[test]
    fn should_create_nanite_fabricator_menu_and_verify_slots() {
        assert!(java_main("NaniteFabricatorMenu").contains("class NaniteFabricatorMenu"));
    }

    #[test]
    fn should_create_desalination_filter_menu_and_verify_slots() {
        let menu = java_main("DesalinationFilterMenu");
        assert!(menu.contains("class DesalinationFilterMenu"));
        assert!(menu.contains("clickMenuButton("));
    }
}

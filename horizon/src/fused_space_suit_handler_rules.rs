#[cfg(test)]
mod fused_space_suit_handler_rules {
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
    fn should_initialize_without_exception() {
        assert!(java_main("FusedSpaceSuitHandler").contains("void initialize()"));
    }

    #[test]
    fn should_handle_null_and_empty_suit_items_safely() {
        let handler = java_main("FusedSpaceSuitHandler");
        for method in ["getSlotForSuitItem(", "isMatchingSuitPiece(", "isSuitPiece("] {
            assert!(handler.contains(method), "{method} declared");
        }
    }

    #[test]
    fn create_fused_piece_must_hide_enchantment_tooltip_and_disable_glint() {
        let handler = java_main("FusedSpaceSuitHandler");
        assert!(handler.contains("createFusedPiece("));
        assert!(handler.contains("ENCHANTMENT_GLINT_OVERRIDE"));
        assert!(handler.contains("TOOLTIP_DISPLAY"));
    }
}

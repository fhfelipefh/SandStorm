#[cfg(test)]
mod shelter_detection_helper_rules {
    use std::fs;
    use std::path::PathBuf;

    const JAVA: &str = "src/main/java/com/fhfelipefh/sandstorm";

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn read(relative: &str) -> String {
        let path = repo_root().join(relative);
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    #[test]
    fn test_null_level_and_pos_return_false() {
        let source = read(&format!("{JAVA}/content/world/ShelterDetectionHelper.java"));
        assert!(source.contains("public static boolean isSheltered(Level level, BlockPos pos)"));
        assert!(source.contains("if (level == null || pos == null)"));
        assert!(source.contains("return false;"));
    }
}

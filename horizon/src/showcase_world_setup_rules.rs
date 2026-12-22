#[cfg(test)]
mod showcase_world_setup_rules {
    use std::fs;
    use std::path::PathBuf;

    const SETUP: &str = "src/test/java/com/fhfelipefh/sandstorm/content/world/ShowcaseWorldSetupTest.java";

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn exists(relative: &str) -> bool {
        repo_root().join(relative).exists()
    }

    #[test]
    fn ensure_void_showcase_world_is_configured() {
        if !exists("run/world/level.dat") {
            return;
        }
        assert!(exists("run/saves/SandStorm_Showcase/level.dat"));

        let path = repo_root().join(SETUP);
        let source = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert!(source.contains("\"SandStorm_Showcase\""));
        assert!(source.contains("\"minecraft:the_void\""));
        assert!(source.contains("putInt(\"GameType\", 1)"));
    }
}

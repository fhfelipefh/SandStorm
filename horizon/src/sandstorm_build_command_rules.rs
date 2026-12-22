#[cfg(test)]
mod sandstorm_build_command_rules {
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

    fn assert_declared(source: &str, names: &[&str]) {
        for name in names {
            assert!(source.contains(&format!("\"{name}\"")), "{name}");
        }
    }

    #[test]
    fn register_should_add_all_build_commands_and_aliases() {
        let source = read(&format!("{JAVA}/content/command/SandstormBuildCommand.java"));
        assert!(source.contains("static void register(CommandDispatcher"));
        assert_declared(
            &source,
            &[
                "sandstorm", "build", "structure", "pos", "player", "instant_build", "finish_build", "clear_area",
                "radius", "sandstorm_build", "sandstorm_build_structure", "sandstorm_finish", "sandstorm_instant",
                "sandstorm_clear", "sandstorm_build_colony", "sandstorm_build_defense", "sandstorm_build_greenhouse",
                "sandstorm_build_mining", "sandstorm_build_energy", "sandstorm_build_ruins", "sandstorm_build_dome",
                "sandstorm_build_citadel", "sandstorm_build_silo", "sandstorm_build_pyramid", "sandstorm_build_castle",
                "sandstorm_build_colossal_castle", "sandstorm_build_castelo", "sandstorm_build_bunker",
                "sandstorm_build_ancient_bunker", "sandstorm_build_dungeon", "width", "depth",
            ],
        );
    }
}

#[cfg(test)]
mod sandstorm_claim_command_rules {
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
    fn register_should_add_claim_commands() {
        let source = read(&format!("{JAVA}/content/command/SandstormClaimCommand.java"));
        for name in [
            "sandstorm_claim", "all", "questId", "sandstorm_resgatar", "tudo", "sandstorm", "claim",
        ] {
            assert!(source.contains(&format!("\"{name}\"")), "{name}");
        }
    }
}

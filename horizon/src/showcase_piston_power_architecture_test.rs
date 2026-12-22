#[cfg(test)]
mod showcase_piston_power_architecture_test {
    use std::fs;
    use std::path::PathBuf;

    const SHOWCASE: &str = "src/main/java/com/fhfelipefh/sandstorm/content/world/ShowcaseAutomation.java";

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    #[test]
    fn every_showcase_piston_must_use_the_powered_redstone_control() {
        let path = repo_root().join(SHOWCASE);
        let source = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));

        assert_eq!(6, source.matches("installPistonPowerControl(level, p").count());
        assert!(source.contains("Blocks.REDSTONE_WIRE.defaultBlockState()"));
        assert!(source.contains("controlBlock.above(), Blocks.LEVER.defaultBlockState().setValue(LeverBlock.FACE, AttachFace.FLOOR)"));
        assert!(source.contains("pistonPos.north(), Blocks.REDSTONE_WIRE.defaultBlockState()"));
    }
}

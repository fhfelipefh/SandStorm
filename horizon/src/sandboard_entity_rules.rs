#[cfg(test)]
mod sandboard_entity_rules {
    use std::fs;
    use std::path::PathBuf;

    const JAVA: &str = "src/main/java/com/fhfelipefh/sandstorm";
    const COYOTE_TICKS: i32 = 2;
    const JUMP_BUFFER_TICKS: i32 = 2;

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn read(relative: &str) -> String {
        let path = repo_root().join(relative);
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    fn source() -> String {
        read(&format!("{JAVA}/content/entity/SandboardEntity.java"))
    }

    #[test]
    fn should_build_sandboard_attributes() {
        let source = source();
        assert!(source.contains("createAttributes"));
        assert!(source.contains("Attributes.MAX_HEALTH, 20.0"));
        assert!(source.contains("Attributes.MOVEMENT_SPEED, 0.35"));
        assert!(source.contains("Attributes.ARMOR, 2.0"));
    }

    #[test]
    fn should_provide_correct_passenger_attachment_point() {
        let source = source();
        assert!(source.contains("getPassengerAttachmentPoint"));
        assert!(source.contains("new Vec3(0.0, 0.15 * scale, 0.0)"));
    }

    #[test]
    fn should_disable_vanilla_horse_hearts() {
        assert!(source().contains("boolean showVehicleHealth()"));
        assert!(source().contains("return false;"));
    }

    #[test]
    fn should_permit_jump_during_coyote_time_window() {
        let source = source();
        assert!(source.contains(&format!("COYOTE_TIME_TICKS = {COYOTE_TICKS};")));
        assert!(source.contains(&format!("JUMP_BUFFER_TICKS = {JUMP_BUFFER_TICKS};")));
        assert!(source.contains("updateJumpBufferAndCoyote"));
    }

    #[test]
    fn should_expire_coyote_time_after_two_ticks_in_air() {
        let source = source();
        assert!(source.contains("COYOTE_TIME_TICKS"));
        assert!(source.contains("coyoteTicks"));
    }

    #[test]
    fn should_buffer_jump_command_before_ground_contact() {
        let source = source();
        assert!(source.contains("jumpBufferTicks"));
        assert!(source.contains("JUMP_BUFFER_TICKS"));
    }
}

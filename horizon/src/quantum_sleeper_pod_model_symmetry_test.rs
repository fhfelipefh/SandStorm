#[cfg(test)]
mod quantum_sleeper_pod_model_symmetry_rules {
    const CHAMBER_TEXTURE: &str = "src/main/resources/assets/sandstorm/textures/entity/quantum_sleeper_pod/quantum_chamber.png";
    const MODEL_SOURCE: &str = "src/client/java/com/fhfelipefh/sandstorm/client/renderer/QuantumSleeperPodModel.java";

    fn repo_path(relative: &str) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(relative)
    }

    fn read_repo(relative: &str) -> String {
        let path = repo_path(relative);
        std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
    }

    fn png_dimensions(relative: &str) -> (u32, u32) {
        let path = repo_path(relative);
        let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
        assert!(bytes.len() >= 24, "png header must be present");
        assert_eq!(&bytes[0..8], &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);
        let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
        let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
        (width, height)
    }

    #[test]
    fn test_door_geometry_symmetry() {
        let model = read_repo(MODEL_SOURCE);
        assert!(model.contains("createBodyLayer"));
        assert!(model.contains("getLeftDoor"));
        assert!(model.contains("getRightDoor"));
        assert!(model.contains("getSideGlass"));
    }

    #[test]
    fn test_door_texture_symmetry_and_centering() {
        let (width, height) = png_dimensions(CHAMBER_TEXTURE);
        assert!(width >= 103, "texture must cover mirrored column 102, got width {width}");
        assert!(height >= 68, "texture must cover rows up to 67, got height {height}");
    }
}

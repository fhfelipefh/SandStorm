#[cfg(test)]
mod showcase_quantum_cloning_test {
    use std::fs;
    use std::path::PathBuf;

    const SHOWCASE: &str = "src/main/java/com/fhfelipefh/sandstorm/content/world/ShowcaseAutomation.java";
    const CLONING_SECTOR: &str = "Laboratório de Clonagem";

    #[derive(Clone, Debug, PartialEq, Eq)]
    struct Footprint {
        name: String,
        min_x: i32,
        max_x: i32,
        min_z: i32,
        max_z: i32,
    }

    impl Footprint {
        fn intersects(&self, other: &Footprint) -> bool {
            self.min_x <= other.max_x
                && self.max_x >= other.min_x
                && self.min_z <= other.max_z
                && self.max_z >= other.min_z
        }
    }

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn read(relative: &str) -> String {
        let path = repo_root().join(relative);
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
    }

    fn parse_footprints(source: &str) -> Vec<Footprint> {
        let marker = "new ShowcaseFootprint(\"";
        let mut footprints = Vec::new();
        let mut rest = source;

        while let Some(index) = rest.find(marker) {
            let after = &rest[index + marker.len()..];
            rest = after;
            let Some(name_end) = after.find('"') else {
                break;
            };
            let name = &after[..name_end];
            let args = &after[name_end..];
            let Some(close) = args.find(')') else {
                continue;
            };
            let parts: Vec<&str> = args[1..close].split(',').map(str::trim).collect();
            if parts.len() != 5 || !parts[0].is_empty() {
                continue;
            }
            let numbers: Option<Vec<i32>> = parts[1..].iter().map(|p| p.parse::<i32>().ok()).collect();
            if let Some(n) = numbers {
                footprints.push(Footprint {
                    name: name.to_string(),
                    min_x: n[0],
                    max_x: n[1],
                    min_z: n[2],
                    max_z: n[3],
                });
            }
        }

        footprints
    }

    fn footprints() -> Vec<Footprint> {
        parse_footprints(&read(SHOWCASE))
    }

    fn validate_showcase_layout(footprints: &[Footprint]) -> Result<(), String> {
        for (index, first) in footprints.iter().enumerate() {
            for second in &footprints[index + 1..] {
                if first.intersects(second) {
                    return Err(format!("Showcase attractions overlap: {} and {}", first.name, second.name));
                }
            }
        }
        Ok(())
    }

    #[test]
    fn cloning_station_must_be_registered_in_showcase_footprints() {
        let footprints = footprints();
        let clone_sector = footprints
            .iter()
            .find(|f| f.name == CLONING_SECTOR)
            .expect("cloning sector registered");

        assert_eq!(80, clone_sector.min_x);
        assert_eq!(104, clone_sector.max_x);
        assert_eq!(34, clone_sector.min_z);
        assert_eq!(54, clone_sector.max_z);
    }

    #[test]
    fn cloning_station_must_never_overlap_other_attractions() {
        let footprints = footprints();
        let clone_sector = footprints
            .iter()
            .find(|f| f.name == CLONING_SECTOR)
            .expect("cloning sector registered");

        for other in &footprints {
            if other.name != clone_sector.name {
                assert!(!clone_sector.intersects(other), "{} intersects {}", clone_sector.name, other.name);
            }
        }
    }

    #[test]
    fn layout_validation_must_accept_cloning_station() {
        assert!(validate_showcase_layout(&footprints()).is_ok());
    }

    #[test]
    fn showcase_automation_must_declare_cloning_commands_and_stations() {
        let code = read(SHOWCASE);

        assert!(code.contains("executeCloneCommand"));
        assert!(code.contains("buildQuantumCloningStation"));
        assert!(code.contains("Commands.literal(\"clone\")"));
        assert!(code.contains("Commands.literal(\"sleeper\")"));
        assert!(code.contains("Setor Leste: Laboratório de Clonagem"));
        assert!(code.contains("Câmaras Quânticas & Vidas Hardcore"));
        assert!(code.contains("Câmara Alfa (2ª Vida)"));
        assert!(code.contains("Câmara Beta (3ª Vida)"));
        assert!(code.contains("Câmara Gamma (Pronta p/ 4ª Vida)"));
        assert!(code.contains("CHITOSAN_EXTRACT"));
        assert!(code.contains("TREHALOSE_SUGAR"));
        assert!(code.contains("OSMOLYTE_GLYCEROL"));
        assert!(code.contains("POTABLE_WATER_BOTTLE"));
        assert!(code.contains("QUANTUM_MIND_MATRIX"));
    }
}

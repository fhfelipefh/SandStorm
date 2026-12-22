#[cfg(test)]
mod showcase_layout_geometry_test {
    use std::fs;
    use std::path::PathBuf;

    const SHOWCASE: &str = "src/main/java/com/fhfelipefh/sandstorm/content/world/ShowcaseAutomation.java";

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
    fn major_attractions_must_never_share_footprint() {
        let footprints = footprints();
        assert!(!footprints.is_empty());
        for index in 0..footprints.len() {
            for other_index in index + 1..footprints.len() {
                let first = &footprints[index];
                let second = &footprints[other_index];
                assert!(!first.intersects(second), "{} overlaps {}", first.name, second.name);
            }
        }
    }

    #[test]
    fn layout_validator_must_accept_the_declared_plan() {
        assert!(validate_showcase_layout(&footprints()).is_ok());
    }

    #[test]
    fn piston_field_must_have_a_visible_buffer_before_the_rappel_station() {
        let footprints = footprints();
        let pistons = footprints
            .iter()
            .find(|f| f.name == "Campo de Pistões")
            .expect("piston field registered");
        let rappel = footprints
            .iter()
            .find(|f| f.name == "Estação de Rapel")
            .expect("rappel station registered");

        assert!(pistons.max_z <= rappel.min_z - 16);
    }
}

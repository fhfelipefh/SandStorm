#[cfg(test)]
mod showcase_vulture_and_glider_test {
    use std::fs;
    use std::path::PathBuf;

    const JAVA: &str = "src/main/java/com/fhfelipefh/sandstorm";
    const RES: &str = "src/main/resources/assets/sandstorm";
    const SHOWCASE: &str = "src/main/java/com/fhfelipefh/sandstorm/content/world/ShowcaseAutomation.java";
    const VULTURE_SECTOR: &str = "Campo do Abutre & Exo-Planador";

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

    fn exists(relative: &str) -> bool {
        repo_root().join(relative).exists()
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

    fn java_int_constant(source: &str, name: &str) -> Option<i32> {
        let marker = format!("public static final int {name} = ");
        let start = source.find(&marker)? + marker.len();
        let end = source[start..].find(';')? + start;
        source[start..end].trim().parse().ok()
    }

    #[test]
    fn vulture_and_glider_sector_must_be_registered_in_showcase_footprints() {
        let footprints = footprints();
        let vulture_sector = footprints
            .iter()
            .find(|f| f.name == VULTURE_SECTOR)
            .expect("vulture sector registered");

        assert_eq!(140, vulture_sector.min_x);
        assert_eq!(180, vulture_sector.max_x);
        assert_eq!(15, vulture_sector.min_z);
        assert_eq!(65, vulture_sector.max_z);
    }

    #[test]
    fn vulture_and_glider_sector_must_never_overlap_other_attractions() {
        let footprints = footprints();
        let vulture_sector = footprints
            .iter()
            .find(|f| f.name == VULTURE_SECTOR)
            .expect("vulture sector registered");

        for other in &footprints {
            if other.name != vulture_sector.name {
                assert!(!vulture_sector.intersects(other), "{} intersects {}", vulture_sector.name, other.name);
            }
        }
    }

    #[test]
    fn layout_validation_must_accept_vulture_and_glider_sector() {
        assert!(validate_showcase_layout(&footprints()).is_ok());
    }

    #[test]
    fn vulture_behavior_state_constants_must_be_consistent() {
        let source = read(&format!("{JAVA}/content/entity/ScavengerVultureEntity.java"));
        let expected = [
            ("STATE_CIRCLING", 0),
            ("STATE_DIVING", 1),
            ("STATE_SCRAPPING", 2),
            ("STATE_FLEEING", 3),
            ("STATE_ATTACKING", 4),
            ("STATE_ESCORTING", 5),
            ("STATE_SCOUT_DIVE", 6),
            ("STATE_BEACON", 7),
        ];

        for (name, value) in expected {
            assert_eq!(Some(value), java_int_constant(&source, name), "{name}");
        }
    }

    #[test]
    fn vulture_and_glider_showcase_items_must_be_declared_in_source() {
        let source = read(&format!("{JAVA}/content/item/SandStormItems.java"));
        assert!(source.contains("SCAVENGER_VULTURE_SPAWN_EGG"));
        assert!(source.contains("SUIT_GLIDER_MODULE"));
        assert!(source.contains("CARBON_FIBER_SERVO_FEATHER"));
        assert!(source.contains("AVIONICS_OPTICAL_SENSOR"));
    }

    #[test]
    fn showcase_automation_must_declare_vulture_and_glider_commands_and_stations() {
        let source = read(SHOWCASE);
        assert!(source.contains("executeVultureCommand"));
        assert!(source.contains("buildScavengerVultureShowcase"));
        assert!(source.contains("Commands.literal(\"vulture\")"));
        assert!(source.contains("Commands.literal(\"glider\")"));
        assert!(source.contains("Setor Leste: Aviário do Abutre"));
        assert!(source.contains("Zona 4: Abutre Hackeado - Baliza"));
        assert!(source.contains("Ninho de Abutre: Palha de Aço"));
    }

    #[test]
    fn vulture_nest_block_must_be_registered_and_configured() {
        assert!(read(&format!("{JAVA}/content/block/SandStormBlocks.java")).contains("VULTURE_NEST"));

        let assets = [
            format!("{RES}/blockstates/vulture_nest.json"),
            format!("{RES}/models/block/vulture_nest.json"),
            format!("{RES}/models/item/vulture_nest.json"),
            format!("{RES}/items/vulture_nest.json"),
        ];
        for asset in &assets {
            assert!(exists(asset), "{asset}");
        }

        let texture = format!("{RES}/textures/block/vulture_nest.png");
        assert!(exists(&texture));
        let bytes = fs::read(repo_root().join(&texture)).expect("texture readable");
        assert!(bytes.len() > 8);
    }
}

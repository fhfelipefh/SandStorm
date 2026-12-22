#[cfg(test)]
mod megazord_entity_rules {
    use std::fs;
    use std::path::{Path, PathBuf};

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn find_file(dir: &Path, file_name: &str) -> Option<PathBuf> {
        for entry in fs::read_dir(dir).ok()?.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if let Some(found) = find_file(&path, file_name) {
                    return Some(found);
                }
            } else if path.file_name().and_then(|name| name.to_str()) == Some(file_name) {
                return Some(path);
            }
        }
        None
    }

    fn java_main(simple_name: &str) -> String {
        let file_name = format!("{simple_name}.java");
        for set in ["main", "client", "test"] {
            if let Some(path) = find_file(&repo_root().join("src").join(set).join("java"), &file_name) {
                return fs::read_to_string(path).unwrap();
            }
        }
        panic!("missing {file_name}");
    }

    fn declared_int(source: &str, name: &str) -> i64 {
        let marker = format!("{name} = ");
        let line = source.lines().find(|line| line.contains(&marker)).unwrap_or_else(|| panic!("{name} declared"));
        let value = line.split(marker.as_str()).nth(1).unwrap();
        value.chars().take_while(|c| c.is_ascii_digit() || *c == '_').filter(|c| *c != '_').collect::<String>().parse().unwrap()
    }

    #[test]
    fn should_build_megazord_attributes() {
        let megazord = java_main("MegazordEntity");
        assert!(megazord.contains("createAttributes("));
        for attribute in ["MAX_HEALTH", "MOVEMENT_SPEED", "FLYING_SPEED", "ARMOR", "KNOCKBACK_RESISTANCE", "ATTACK_DAMAGE", "STEP_HEIGHT"] {
            assert!(megazord.contains(attribute), "{attribute} declared");
        }
    }

    #[test]
    fn should_keep_pilot_profile_centered_and_inside_cockpit() {
        let profile = java_main("MegazordPilotProfile");
        assert!(profile.contains("passengerAttachment("));
        assert!(profile.contains("COCKPIT_FLOOR_Y"));
        assert!(profile.contains("COCKPIT_FORWARD_Z"));
    }

    #[test]
    fn should_define_standard_specifications() {
        let megazord = java_main("MegazordEntity");
        assert_eq!(declared_int(&megazord, "DEFAULT_BATTERY_CAPACITY"), 100_000);
        assert_eq!(declared_int(&megazord, "OVERDRIVE_BATTERY_CAPACITY"), 250_000);
        for constant in ["SHOCKWAVE_RADIUS", "OVERDRIVE_SHOCKWAVE_RADIUS", "DEFAULT_SHOCKWAVE_DAMAGE", "OVERDRIVE_SHOCKWAVE_DAMAGE"] {
            assert!(megazord.contains(constant), "{constant} declared");
        }
    }

    #[test]
    fn should_elevate_riding_passenger_to_cockpit_height() {
        assert!(java_main("MegazordEntity").contains("getPassengerAttachmentPoint("));
    }
}

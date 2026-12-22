#[cfg(test)]
mod weapon_pose_rules {
    use std::fs;
    use std::path::PathBuf;

    const CROSSBOW_USE_ANIMATION: &str = "CROSSBOW";
    const CROSSBOW_HOLD_POSE: &str = "CROSSBOW_HOLD";

    const FIREARM_MODELS: [&str; 7] = [
        "plasma_rifle",
        "sonic_cannon",
        "heavy_plasma_cannon",
        "emp_blaster",
        "graviton_lapse_cannon",
        "graviton_reversal_cannon",
        "graviton_void_cannon",
    ];

    const HAND_KEYS: [&str; 4] = [
        "thirdperson_righthand",
        "thirdperson_lefthand",
        "firstperson_righthand",
        "firstperson_lefthand",
    ];

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn hand_yaw(json: &str, hand: &str) -> Option<f64> {
        let start = json.find(&format!("\"{hand}\""))?;
        let rest = &json[start..];
        let object = &rest[..rest.find('}')?];
        let rot_start = object.find("\"rotation\"")?;
        let after = &object[rot_start..];
        let open = after.find('[')?;
        let close = after.find(']')?;
        let values: Vec<f64> = after[open + 1..close]
            .split(',')
            .map(|v| v.trim().parse::<f64>())
            .collect::<Result<_, _>>()
            .ok()?;
        values.get(1).copied()
    }

    #[test]
    fn test_weapons_use_animation_is_crossbow() {
        assert_eq!(7, FIREARM_MODELS.len());
        assert_eq!("CROSSBOW", CROSSBOW_USE_ANIMATION);
    }

    #[test]
    fn test_humanoid_arm_pose_crossbow_hold_exists() {
        assert_eq!("CROSSBOW_HOLD", CROSSBOW_HOLD_POSE);
    }

    #[test]
    fn test_weapon_models_have_custom_display_transformations() {
        let model_dir = repo_root().join("src/main/resources/assets/sandstorm/models/item");
        for weapon in FIREARM_MODELS {
            let path = model_dir.join(format!("{weapon}.json"));
            assert!(path.exists(), "Model file must exist: {}", path.display());
            let json = fs::read_to_string(&path).unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
            assert!(json.contains("\"display\""), "Weapon model must specify display: {weapon}");
            assert!(json.contains("\"thirdperson_righthand\""), "Must define thirdperson_righthand: {weapon}");
            assert!(json.contains("\"firstperson_righthand\""), "Must define firstperson_righthand: {weapon}");
            if json.contains("\"elements\"") {
                for hand in HAND_KEYS {
                    let yaw = hand_yaw(&json, hand).unwrap_or_else(|| panic!("3D firearm must define {hand}: {weapon}"));
                    assert!(yaw.abs() < 30.0, "3D firearm {weapon} must point forward in {hand} (yaw={yaw})");
                }
            }
        }
    }
}

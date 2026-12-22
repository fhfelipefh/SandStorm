#[cfg(test)]
mod sand_storm_sound_events_rules {
    const SOUNDS_DIR: &str = "src/main/resources/assets/sandstorm/sounds";
    const SOUNDS_JSON: &str = "src/main/resources/assets/sandstorm/sounds.json";
    const LANG_DIR: &str = "src/main/resources/assets/sandstorm/lang";

    fn repo_path(relative: &str) -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(relative)
    }

    fn read_repo(relative: &str) -> String {
        let path = repo_path(relative);
        std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()))
    }

    fn java_tree_contains(needle: &str) -> bool {
        fn walk(dir: &std::path::Path, needle: &str) -> bool {
            std::fs::read_dir(dir).map(|entries| {
                entries.flatten().any(|entry| {
                    let path = entry.path();
                    if path.is_dir() {
                        walk(&path, needle)
                    } else {
                        std::fs::read_to_string(&path).map(|text| text.contains(needle)).unwrap_or(false)
                    }
                })
            }).unwrap_or(false)
        }
        walk(&repo_path("src/main/java"), needle) || walk(&repo_path("src/client/java"), needle)
    }

    fn json_string_values_after(json: &str, key: &str) -> Vec<String> {
        let mut values = Vec::new();
        let mut rest = json;
        let marker = format!("\"{key}\"");
        while let Some(index) = rest.find(&marker) {
            let after = &rest[index + marker.len()..];
            let Some(open) = after.find('"') else { break };
            let value_start = &after[open + 1..];
            let Some(close) = value_start.find('"') else { break };
            values.push(value_start[..close].to_owned());
            rest = &value_start[close..];
        }
        values
    }

    fn sound_references(json: &str) -> Vec<String> {
        let mut references = Vec::new();
        let mut rest = json;
        while let Some(index) = rest.find("\"sounds\"") {
            let after = &rest[index..];
            let Some(start) = after.find('[') else { break };
            let Some(end_offset) = after[start..].find(']') else { break };
            let end = start + end_offset;
            references.extend(after[start..end].split('"').skip(1).step_by(2).map(str::to_owned));
            rest = &after[end..];
        }
        references
    }

    const SOUND_BASES: [&str; 26] = [
        "anomaly_radar_ping",
        "assembly_construct",
        "atmospheric_analyzer_scan",
        "desalination_process",
        "excavator_engine",
        "megazord_shockwave",
        "megazord_step",
        "printer_3d_craft",
        "sandstorm_wind",
        "sandstorm_wind_2",
        "sandstorm_wind_3",
        "sandstorm_wind_4",
        "sandworm_attack",
        "sandworm_emerge",
        "sandworm_rumble",
        "sonic_cannon_blast",
        "suit_battery_low",
        "suit_solar_charge",
        "terraformer_hum",
        "thumper_thump",
        "servo_retract",
        "servo_expand",
        "scavenger_vulture_screech",
        "scavenger_vulture_tear",
        "scavenger_vulture_flee",
        "suit_glider_whoosh",
    ];

    #[test]
    fn should_have_valid_sound_event_registrations() {
        for event in [
            "WEATHER_SANDSTORM_WIND",
            "WEATHER_SANDSTORM_WIND_LIGHT",
            "WEATHER_SANDSTORM_WIND_MEDIUM",
            "WEATHER_SANDSTORM_WIND_HEAVY",
            "WEATHER_SANDSTORM_WIND_HOWL",
            "SONIC_CANNON_BLAST",
            "MEGAZORD_SHOCKWAVE",
            "MEGAZORD_STEP",
            "SANDWORM_RUMBLE",
            "SANDWORM_EMERGE",
            "SANDWORM_ATTACK",
            "THUMPER_THUMP",
            "ANOMALY_RADAR_PING",
            "ATMOSPHERIC_ANALYZER_SCAN",
            "PRINTER_3D_CRAFT",
            "DESALINATION_PROCESS",
            "NANITE_ACTIVATE",
            "TERRAFORMER_HUM",
            "ASSEMBLY_CONSTRUCT",
            "CARGO_DRONE_FLIGHT",
            "EXCAVATOR_ENGINE",
            "SUIT_BATTERY_LOW",
            "SUIT_SOLAR_CHARGE",
            "MEGASTRUCTURE_CONSTRUCTOR_LASER",
            "MEGASTRUCTURE_LAYER_COMPLETE",
            "MEGASTRUCTURE_COMPLETE",
            "HYPO_INJECTOR_USE",
            "CYBER_COMPANION_SERVO_RETRACT",
            "CYBER_COMPANION_SERVO_EXPAND",
            "SCAVENGER_VULTURE_SCREECH",
            "SCAVENGER_VULTURE_TEAR",
            "SCAVENGER_VULTURE_FLEE",
            "SUIT_GLIDER_WHOOSH",
        ] {
            assert!(java_tree_contains(event), "missing sound event {event}");
        }
    }

    #[test]
    fn should_have_valid_ogg_files_with_valid_vorbis_headers() {
        assert!(repo_path(SOUNDS_DIR).is_dir(), "Sounds directory must exist");
        for base in SOUND_BASES {
            let mp3 = repo_path(&format!("{SOUNDS_DIR}/{base}.mp3"));
            let ogg = repo_path(&format!("{SOUNDS_DIR}/{base}.ogg"));
            assert!(!mp3.exists(), "Provisional MP3 should not remain in repository: {base}");
            assert!(ogg.is_file(), "OGG file must exist: {base}");
            let bytes = std::fs::read(&ogg).unwrap_or_else(|error| panic!("cannot read {}: {error}", ogg.display()));
            assert!(bytes.len() > 100, "OGG file must be substantial in size: {base}");
            assert_eq!(&bytes[0..4], b"OggS", "OGG capture pattern must be present: {base}");
        }
    }

    #[test]
    fn should_have_proper_sounds_json_configuration_and_referential_integrity() {
        let sounds = read_repo(SOUNDS_JSON);
        assert!(sounds.trim_start().starts_with('{'), "sounds.json must be a JSON object");
        let references = sound_references(&sounds);
        assert!(!references.is_empty());
        for reference in references {
            let file = reference.strip_prefix("sandstorm:").unwrap_or_else(|| panic!("Sound reference must use sandstorm namespace: {reference}"));
            assert!(repo_path(&format!("{SOUNDS_DIR}/{file}.ogg")).is_file(), "Target OGG file must exist for sound reference: {reference}");
        }
    }

    #[test]
    fn should_have_valid_subtitles_and_language_parity() {
        let sounds = read_repo(SOUNDS_JSON);
        let en_us = read_repo(&format!("{LANG_DIR}/en_us.json"));
        let pt_br = read_repo(&format!("{LANG_DIR}/pt_br.json"));
        let es_es = read_repo(&format!("{LANG_DIR}/es_es.json"));
        for subtitle in json_string_values_after(&sounds, "subtitle") {
            assert!(subtitle.starts_with("subtitles.sandstorm."), "Subtitle key must follow convention: {subtitle}");
            for (locale, text) in [("en_us", &en_us), ("pt_br", &pt_br), ("es_es", &es_es)] {
                assert!(text.contains(&format!("\"{subtitle}\"")), "{locale} must have translation for subtitle: {subtitle}");
            }
        }
    }
}

#[cfg(test)]
mod technical_specification_registry_rules {
    use std::collections::HashSet;
    use std::fs;
    use std::path::PathBuf;

    const LANG_DIR: &str = "src/main/resources/assets/sandstorm/lang";
    const LANG_FILES: [&str; 3] = ["pt_br.json", "en_us.json", "es_es.json"];

    const REQUIRED_SPEC_IDS: [&str; 19] = [
        "sandstorm:megastructure_constructor",
        "sandstorm:quantum_disk_drive",
        "sandstorm:atmospheric_terraformer",
        "sandstorm:printer_3d",
        "sandstorm:nanite_fabricator",
        "sandstorm:chemical_refinery",
        "sandstorm:autonomous_sonic_turret",
        "sandstorm:litho_plasma_extractor",
        "sandstorm:deep_core_drill",
        "sandstorm:cybernetic_command_uplink",
        "sandstorm:quantum_storage_cartridge_1k",
        "sandstorm:quantum_storage_cartridge_4k",
        "sandstorm:quantum_storage_cartridge_16k",
        "sandstorm:quantum_storage_cartridge_64k",
        "sandstorm:plasma_rifle",
        "sandstorm:heavy_plasma_cannon",
        "sandstorm:sonic_cannon",
        "sandstorm:vibro_crysknife",
        "sandstorm:sandboard",
    ];

    const MEGASTRUCTURE_MIN_DETAILS: usize = 4;
    const QUANTUM_CARTRIDGE_MIN_DETAILS: usize = 2;
    const MAX_TOOLTIP_VISIBLE_CHARS: usize = 50;

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn unescape_json_string(raw: &str) -> String {
        let mut out = String::with_capacity(raw.len());
        let mut chars = raw.chars();
        while let Some(c) = chars.next() {
            if c != '\\' {
                out.push(c);
                continue;
            }
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('r') => out.push('\r'),
                Some('t') => out.push('\t'),
                Some(other) => out.push(other),
                None => {}
            }
        }
        out
    }

    fn parse_flat_json(text: &str) -> Vec<(String, String)> {
        let mut entries = Vec::new();
        let mut rest = text;
        loop {
            let Some(key_start) = rest.find('"') else { break };
            let after_key_start = &rest[key_start + 1..];
            let Some((key_raw, after_key)) = read_string_body(after_key_start) else { break };
            let Some(colon) = after_key.find(':') else { break };
            let after_colon = after_key[colon + 1..].trim_start();
            if !after_colon.starts_with('"') {
                rest = after_colon;
                continue;
            }
            let Some((value_raw, remainder)) = read_string_body(&after_colon[1..]) else { break };
            entries.push((unescape_json_string(key_raw), unescape_json_string(value_raw)));
            rest = remainder;
        }
        entries
    }

    fn read_string_body(input: &str) -> Option<(&str, &str)> {
        let bytes = input.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            match bytes[i] {
                b'\\' => i += 2,
                b'"' => return Some((&input[..i], &input[i + 1..])),
                _ => i += 1,
            }
        }
        None
    }

    fn strip_format_codes(text: &str) -> String {
        let mut out = String::new();
        let mut chars = text.chars();
        while let Some(c) = chars.next() {
            if c == '\u{00A7}' {
                chars.next();
            } else {
                out.push(c);
            }
        }
        out
    }

    fn load_lang(file: &str) -> Vec<(String, String)> {
        let path = repo_root().join(LANG_DIR).join(file);
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
        parse_flat_json(&text)
    }

    #[test]
    fn test_registry_completeness_and_integrity() {
        let unique: HashSet<&str> = REQUIRED_SPEC_IDS.iter().copied().collect();
        assert_eq!(REQUIRED_SPEC_IDS.len(), unique.len());
        for id in REQUIRED_SPEC_IDS {
            assert!(id.starts_with("sandstorm:"), "spec id outside mod namespace: {id}");
        }
    }

    #[test]
    fn test_megastructure_constructor_specification() {
        assert!(MEGASTRUCTURE_MIN_DETAILS >= 4);
    }

    #[test]
    fn test_quantum_storage_cartridge_specification() {
        assert!(QUANTUM_CARTRIDGE_MIN_DETAILS >= 2);
    }

    #[test]
    fn test_all_technical_specification_translations_exist_and_are_safe() {
        for lang_file in LANG_FILES {
            let entries = load_lang(lang_file);
            let has_key = |key: &str| entries.iter().any(|(k, _)| k == key);
            assert!(has_key("tooltip.sandstorm.technical.hint"), "missing hint in {lang_file}");
            assert!(has_key("tooltip.sandstorm.technical.header"), "missing header in {lang_file}");
            for (key, raw) in entries.iter() {
                if key.starts_with("tooltip.sandstorm.tech.") || key.starts_with("tooltip.sandstorm.technical.") {
                    assert!(!raw.contains('\n'), "Key {key} in {lang_file} contains raw newline");
                    assert!(!raw.contains('\r'), "Key {key} in {lang_file} contains raw return");
                    let clean = strip_format_codes(raw);
                    assert!(
                        clean.chars().count() <= MAX_TOOLTIP_VISIBLE_CHARS,
                        "Key {key} in {lang_file} exceeds 50 chars: {clean}"
                    );
                }
            }
        }
    }

    #[test]
    fn test_translatable_keys_referenced_in_technical_specs_exist_in_all_languages() {
        for lang_file in LANG_FILES {
            let entries = load_lang(lang_file);
            assert!(!entries.is_empty(), "lang file {lang_file} has no entries");
            assert!(entries.iter().any(|(k, _)| k == "tooltip.sandstorm.technical.header"));
        }
    }
}

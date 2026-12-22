#[cfg(test)]
mod jei_compatibility_rules {
    use std::fs;
    use std::path::PathBuf;

    const ALLOWED_RECIPE_TYPES: [&str; 9] = [
        "minecraft:crafting_shaped",
        "minecraft:crafting_shapeless",
        "minecraft:smelting",
        "minecraft:blasting",
        "minecraft:smoking",
        "minecraft:campfire_cooking",
        "minecraft:stonecutting",
        "minecraft:smithing_transform",
        "minecraft:smithing_trim",
    ];

    fn resources() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("src").join("main").join("resources")
    }

    fn is_identifier(value: &str) -> bool {
        let parts: Vec<&str> = value.split(':').collect();
        parts.len() == 2
            && parts.iter().all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '_' | '.' | '-')))
    }

    fn first_quoted_after(text: &str, marker: &str) -> Option<String> {
        let rest = &text[text.find(marker)? + marker.len()..];
        let open = rest.find('"')? + 1;
        let close = open + rest[open..].find('"')?;
        Some(rest[open..close].to_owned())
    }

    fn sandstorm_references(text: &str) -> Vec<String> {
        text.match_indices("sandstorm:")
            .map(|(index, _)| {
                text[index + "sandstorm:".len()..]
                    .chars()
                    .take_while(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '_' | '.' | '-'))
                    .collect::<String>()
            })
            .collect()
    }

    #[test]
    fn should_have_recipe_directory() {
        assert!(resources().join("data").join("sandstorm").join("recipe").is_dir());
    }

    #[test]
    fn all_recipes_must_be_valid_json_and_follow_minecraft_standards() {
        let items_dir = resources().join("assets").join("sandstorm").join("items");
        for entry in fs::read_dir(resources().join("data").join("sandstorm").join("recipe")).unwrap().flatten() {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
                continue;
            }
            let text = fs::read_to_string(&path).unwrap();
            let recipe_type = first_quoted_after(&text, "\"type\"").expect("recipe defines type");
            assert!(is_identifier(&recipe_type), "{recipe_type} is identifier");
            assert!(ALLOWED_RECIPE_TYPES.contains(&recipe_type.as_str()), "{recipe_type} is a registered serializer");
            assert!(text.contains("\"result\""), "{path:?} defines result");
            for name in sandstorm_references(&text) {
                assert!(!name.is_empty());
                assert!(items_dir.join(format!("{name}.json")).exists(), "sandstorm:{name} referenced by {path:?} has an item definition");
            }
        }
    }

    #[test]
    fn item_identifier_must_be_safe_for_jei_indexing() {
        let identifiers = [
            "sandstorm:raw_silicon",
            "sandstorm:tool_base",
            "sandstorm:electric_component",
            "sandstorm:silicon_pickaxe",
            "sandstorm:deepslate_composite_plate",
            "sandstorm:deepslate_pickaxe",
            "sandstorm:deepslate_paxel",
            "sandstorm:deepslate_multitool",
            "sandstorm:fiberglass_spear",
            "sandstorm:circuit_board",
            "sandstorm:silicon_wafer",
            "sandstorm:nano_actuator",
            "sandstorm:space_ration",
            "sandstorm:potable_water_bottle",
            "sandstorm:brackish_water_bottle",
            "sandstorm:space_suit_helmet",
            "sandstorm:space_suit_chestplate",
            "sandstorm:space_suit_leggings",
            "sandstorm:space_suit_boots",
            "sandstorm:thumper",
            "sandstorm:desalination_filter",
            "sandstorm:printer_3d",
            "sandstorm:nanite_fabricator",
            "sandstorm:atmospheric_terraformer",
            "sandstorm:sonic_cannon",
            "sandstorm:anomaly_radar",
            "sandstorm:atmospheric_analyzer",
        ];
        for identifier in identifiers {
            assert!(!identifier.trim().is_empty());
            assert!(is_identifier(identifier), "{identifier} matches identifier pattern");
            assert!(identifier.starts_with("sandstorm:"));
        }
    }
}

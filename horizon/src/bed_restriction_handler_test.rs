#[cfg(test)]
mod bed_restriction_handler_rules {
    const VANILLA_BED_COLORS: [&str; 16] = [
        "white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray", "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black",
    ];

    fn is_bed_path(path: Option<&str>) -> bool {
        match path {
            Some(p) => p.strip_suffix("_bed").is_some_and(|color| VANILLA_BED_COLORS.contains(&color)),
            None => false,
        }
    }

    fn is_bed_identifier(namespace: Option<&str>, path: Option<&str>) -> bool {
        namespace == Some("minecraft") && is_bed_path(path)
    }

    #[test]
    fn should_identify_all_vanilla_bed_paths() {
        for bed in VANILLA_BED_COLORS.iter().map(|c| format!("{c}_bed")) {
            assert!(is_bed_path(Some(bed.as_str())), "{bed}");
        }
    }

    #[test]
    fn should_not_identify_non_bed_paths() {
        for other in ["sand", "red_sand", "stone", "iron_pickaxe", "wooden_door", "crafting_table"] {
            assert!(!is_bed_path(Some(other)), "{other}");
        }
    }

    #[test]
    fn should_handle_null_path_safely() {
        assert!(!is_bed_path(None));
    }

    #[test]
    fn should_identify_vanilla_bed_identifiers() {
        assert!(is_bed_identifier(Some("minecraft"), Some("white_bed")));
        assert!(is_bed_identifier(Some("minecraft"), Some("red_bed")));
        assert!(!is_bed_identifier(Some("minecraft"), Some("sand")));
        assert!(!is_bed_identifier(Some("other_mod"), Some("white_bed")));
        assert!(!is_bed_identifier(None, None));
    }

    #[test]
    fn should_identify_vanilla_bed_items() {
        let items = [("white_bed", true), ("red_bed", true), ("black_bed", true), ("sand", false), ("iron_ingot", false), ("bread", false)];
        for (id, expected) in items {
            assert_eq!(is_bed_path(Some(id)), expected, "{id}");
        }
    }

    #[test]
    fn should_identify_vanilla_bed_blocks() {
        assert!(is_bed_path(Some("white_bed")));
        assert!(is_bed_path(Some("red_bed")));
        assert!(!is_bed_path(Some("sand")));
        assert!(!is_bed_path(Some("stone")));
        assert!(!is_bed_path(None));
    }
}

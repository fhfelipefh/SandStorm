#[cfg(test)]
mod technology_tool_restriction_handler_rules {
    type ItemId<'a> = (&'a str, &'a str);

    const RESTRICTED_VANILLA_TOOLS: [&str; 18] = [
        "wooden_pickaxe",
        "stone_pickaxe",
        "iron_pickaxe",
        "golden_pickaxe",
        "diamond_pickaxe",
        "netherite_pickaxe",
        "wooden_axe",
        "stone_axe",
        "iron_axe",
        "diamond_axe",
        "wooden_sword",
        "stone_sword",
        "iron_sword",
        "diamond_sword",
        "wooden_hoe",
        "stone_hoe",
        "iron_hoe",
        "diamond_hoe",
    ];

    const SHOVELS: [&str; 6] = [
        "wooden_shovel",
        "stone_shovel",
        "iron_shovel",
        "golden_shovel",
        "diamond_shovel",
        "netherite_shovel",
    ];

    fn is_shovel(path: Option<&str>) -> bool {
        path.is_some_and(|p| p.ends_with("_shovel"))
    }

    fn is_restricted_tool_name(path: Option<&str>) -> bool {
        match path {
            None => false,
            Some(p) if is_shovel(Some(p)) => false,
            Some(p) => {
                p.ends_with("_pickaxe")
                    || p.ends_with("_axe")
                    || p.ends_with("_sword")
                    || p.ends_with("_hoe")
            }
        }
    }

    fn is_restricted_vanilla_tool(id: Option<ItemId>) -> bool {
        match id {
            Some((namespace, path)) if namespace == "minecraft" => {
                is_restricted_tool_name(Some(path))
            }
            _ => false,
        }
    }

    fn is_authorized_mining_tool(namespace: &str, path: &str) -> bool {
        namespace == "sandstorm"
            && matches!(
                path,
                "silicon_pickaxe" | "deepslate_pickaxe" | "deepslate_paxel" | "deepslate_multitool"
            )
    }

    fn is_authorized_mining_stack(id: Option<ItemId>) -> bool {
        match id {
            Some((namespace, path)) => is_authorized_mining_tool(namespace, path),
            None => false,
        }
    }

    #[test]
    fn should_identify_restricted_vanilla_tools_by_path() {
        for tool_path in RESTRICTED_VANILLA_TOOLS {
            assert!(is_restricted_tool_name(Some(tool_path)), "{tool_path}");
        }
    }

    #[test]
    fn should_permit_all_shovels_for_sand_gathering() {
        for shovel in SHOVELS {
            assert!(!is_restricted_tool_name(Some(shovel)), "{shovel}");
            assert!(is_shovel(Some(shovel)), "{shovel}");
        }
    }

    #[test]
    fn should_correctly_restrict_vanilla_pickaxes_and_permit_shovels() {
        assert!(is_restricted_vanilla_tool(Some(("minecraft", "wooden_pickaxe"))));
        assert!(is_restricted_vanilla_tool(Some(("minecraft", "iron_pickaxe"))));
        assert!(is_restricted_vanilla_tool(Some(("minecraft", "diamond_pickaxe"))));

        assert!(!is_restricted_vanilla_tool(Some(("minecraft", "wooden_shovel"))));
        assert!(!is_restricted_vanilla_tool(Some(("minecraft", "iron_shovel"))));
        assert!(!is_restricted_vanilla_tool(Some(("minecraft", "diamond_shovel"))));
    }

    #[test]
    fn should_not_restrict_non_vanilla_or_non_tool_items() {
        assert!(!is_restricted_vanilla_tool(None));
        assert!(!is_restricted_vanilla_tool(Some(("minecraft", "sand"))));
        assert!(!is_restricted_vanilla_tool(Some(("minecraft", "red_sand"))));
        assert!(!is_restricted_vanilla_tool(Some(("minecraft", "bread"))));
        assert!(!is_restricted_vanilla_tool(Some(("minecraft", "glass_bottle"))));
        assert!(!is_restricted_vanilla_tool(Some(("sandstorm", "iron_pickaxe"))));
    }

    #[test]
    fn should_recognize_shovel_names_correctly() {
        assert!(is_shovel(Some("iron_shovel")));
        assert!(is_shovel(Some("diamond_shovel")));
        assert!(!is_shovel(Some("diamond_pickaxe")));
        assert!(!is_shovel(Some("sand")));
        assert!(!is_shovel(None));
    }

    #[test]
    fn should_authorize_silicon_pickaxe_for_mining() {
        assert!(is_authorized_mining_tool("sandstorm", "silicon_pickaxe"));
        assert!(is_authorized_mining_tool("sandstorm", "deepslate_pickaxe"));
        assert!(is_authorized_mining_tool("sandstorm", "deepslate_paxel"));
        assert!(is_authorized_mining_tool("sandstorm", "deepslate_multitool"));
        assert!(!is_authorized_mining_tool("minecraft", "iron_pickaxe"));
        assert!(!is_authorized_mining_tool("minecraft", "diamond_pickaxe"));
        assert!(!is_authorized_mining_stack(Some(("minecraft", "iron_pickaxe"))));
        assert!(!is_authorized_mining_stack(None));
    }
}

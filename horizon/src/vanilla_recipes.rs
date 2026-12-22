pub const OVERRIDES: [(&str, &[u8]); 29] = [
    ("anvil", include_bytes!("../../src/main/resources/data/minecraft/recipe/anvil.json")),
    ("brewing_stand", include_bytes!("../../src/main/resources/data/minecraft/recipe/brewing_stand.json")),
    ("chipped_anvil", include_bytes!("../../src/main/resources/data/minecraft/recipe/chipped_anvil.json")),
    ("damaged_anvil", include_bytes!("../../src/main/resources/data/minecraft/recipe/damaged_anvil.json")),
    ("diamond_axe", include_bytes!("../../src/main/resources/data/minecraft/recipe/diamond_axe.json")),
    ("diamond_hoe", include_bytes!("../../src/main/resources/data/minecraft/recipe/diamond_hoe.json")),
    ("diamond_pickaxe", include_bytes!("../../src/main/resources/data/minecraft/recipe/diamond_pickaxe.json")),
    ("diamond_sword", include_bytes!("../../src/main/resources/data/minecraft/recipe/diamond_sword.json")),
    ("enchanting_table", include_bytes!("../../src/main/resources/data/minecraft/recipe/enchanting_table.json")),
    ("golden_axe", include_bytes!("../../src/main/resources/data/minecraft/recipe/golden_axe.json")),
    ("golden_hoe", include_bytes!("../../src/main/resources/data/minecraft/recipe/golden_hoe.json")),
    ("golden_pickaxe", include_bytes!("../../src/main/resources/data/minecraft/recipe/golden_pickaxe.json")),
    ("golden_sword", include_bytes!("../../src/main/resources/data/minecraft/recipe/golden_sword.json")),
    ("iron_axe", include_bytes!("../../src/main/resources/data/minecraft/recipe/iron_axe.json")),
    ("iron_hoe", include_bytes!("../../src/main/resources/data/minecraft/recipe/iron_hoe.json")),
    ("iron_pickaxe", include_bytes!("../../src/main/resources/data/minecraft/recipe/iron_pickaxe.json")),
    ("iron_sword", include_bytes!("../../src/main/resources/data/minecraft/recipe/iron_sword.json")),
    ("netherite_axe", include_bytes!("../../src/main/resources/data/minecraft/recipe/netherite_axe.json")),
    ("netherite_hoe", include_bytes!("../../src/main/resources/data/minecraft/recipe/netherite_hoe.json")),
    ("netherite_pickaxe", include_bytes!("../../src/main/resources/data/minecraft/recipe/netherite_pickaxe.json")),
    ("netherite_sword", include_bytes!("../../src/main/resources/data/minecraft/recipe/netherite_sword.json")),
    ("stone_axe", include_bytes!("../../src/main/resources/data/minecraft/recipe/stone_axe.json")),
    ("stone_hoe", include_bytes!("../../src/main/resources/data/minecraft/recipe/stone_hoe.json")),
    ("stone_pickaxe", include_bytes!("../../src/main/resources/data/minecraft/recipe/stone_pickaxe.json")),
    ("stone_sword", include_bytes!("../../src/main/resources/data/minecraft/recipe/stone_sword.json")),
    ("wooden_axe", include_bytes!("../../src/main/resources/data/minecraft/recipe/wooden_axe.json")),
    ("wooden_hoe", include_bytes!("../../src/main/resources/data/minecraft/recipe/wooden_hoe.json")),
    ("wooden_pickaxe", include_bytes!("../../src/main/resources/data/minecraft/recipe/wooden_pickaxe.json")),
    ("wooden_sword", include_bytes!("../../src/main/resources/data/minecraft/recipe/wooden_sword.json")),
];

pub fn pack_files() -> impl Iterator<Item = (String, Vec<u8>)> {
    OVERRIDES.iter().map(|(name, bytes)| (format!("recipe/minecraft:{name}"), bytes.to_vec()))
}

#[cfg(test)]
mod vanilla_recipes_rules {
    use super::*;

    #[test]
    fn every_java_override_is_offered_under_its_vanilla_id() {
        let files: Vec<(String, Vec<u8>)> = pack_files().collect();
        assert_eq!(files.len(), OVERRIDES.len());
        assert!(files.iter().any(|(path, _)| path == "recipe/minecraft:enchanting_table"));
        assert!(files.iter().all(|(_, bytes)| bytes.starts_with(b"{")));
    }
}

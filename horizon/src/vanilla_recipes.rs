pub const OVERRIDES: [(&str, &str); 5] = [
    ("anvil", r##"{
  "type": "minecraft:crafting_shapeless",
  "category": "misc",
  "ingredients": [
    "sandstorm:ancient_data_core"
  ],
  "result": {
    "count": 1,
    "id": "minecraft:anvil"
  }
}"##),
    ("brewing_stand", r##"{
  "type": "minecraft:crafting_shapeless",
  "category": "misc",
  "ingredients": [
    "sandstorm:ancient_data_core"
  ],
  "result": {
    "count": 1,
    "id": "minecraft:brewing_stand"
  }
}"##),
    ("chipped_anvil", r##"{
  "type": "minecraft:crafting_shapeless",
  "category": "misc",
  "ingredients": [
    "sandstorm:ancient_data_core"
  ],
  "result": {
    "count": 1,
    "id": "minecraft:chipped_anvil"
  }
}"##),
    ("damaged_anvil", r##"{
  "type": "minecraft:crafting_shapeless",
  "category": "misc",
  "ingredients": [
    "sandstorm:ancient_data_core"
  ],
  "result": {
    "count": 1,
    "id": "minecraft:damaged_anvil"
  }
}"##),
    ("enchanting_table", r##"{
  "type": "minecraft:crafting_shapeless",
  "category": "misc",
  "ingredients": [
    "sandstorm:ancient_data_core"
  ],
  "result": {
    "count": 1,
    "id": "minecraft:enchanting_table"
  }
}"##),
];

pub fn pack_files() -> impl Iterator<Item = (String, Vec<u8>)> {
    OVERRIDES.iter().map(|(name, json)| (format!("recipe/minecraft:{name}"), json.as_bytes().to_vec()))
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

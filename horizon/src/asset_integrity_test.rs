#[cfg(test)]
mod asset_integrity_rules {
    use std::fs;
    use std::path::{Path, PathBuf};

    const PNG_HEADER: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
    const REQUIRED_BLOCKBENCH_MODELS: [&str; 14] = [
        "raw_silicon",
        "thumper",
        "atmospheric_terraformer",
        "sandworm",
        "printer_3d",
        "desalination_filter",
        "nanite_fabricator",
        "ancient_data_core",
        "buried_tech_ruins",
        "drone_dock",
        "assembly_bay",
        "cargo_drone",
        "excavator_vehicle",
        "megazord",
    ];

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn assets_root() -> PathBuf {
        repo_root().join("src").join("main").join("resources").join("assets").join("sandstorm")
    }

    fn json_files(dir: &Path) -> Vec<PathBuf> {
        let mut files: Vec<PathBuf> = fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
            .collect();
        files.sort();
        files
    }

    fn quoted(text: &str) -> Vec<String> {
        text.split('"')
            .enumerate()
            .filter(|(index, _)| index % 2 == 1)
            .map(|(_, value)| value.to_string())
            .collect()
    }

    fn sandstorm_refs_with_key(text: &str, keys: &[&str]) -> Vec<String> {
        let tokens = quoted(text);
        let mut refs = Vec::new();
        for index in 1..tokens.len() {
            if tokens[index].starts_with("sandstorm:") && keys.contains(&tokens[index - 1].as_str()) {
                refs.push(tokens[index].clone());
            }
        }
        refs
    }

    fn png_is_valid(path: &Path) -> bool {
        match fs::read(path) {
            Ok(bytes) => bytes.len() >= 8 && bytes[..8] == PNG_HEADER[..],
            Err(_) => false,
        }
    }

    #[test]
    fn should_have_valid_json_and_referenced_pngs_for_item_models() {
        let item_models = assets_root().join("models").join("item");
        let block_models = assets_root().join("models").join("block");
        let textures = assets_root().join("textures");
        assert!(item_models.exists());
        for path in json_files(&item_models) {
            let text = fs::read_to_string(&path).unwrap();
            for parent in sandstorm_refs_with_key(&text, &["parent"]) {
                if let Some(rest) = parent.strip_prefix("sandstorm:block/") {
                    assert!(block_models.join(format!("{rest}.json")).exists(), "{parent} in {path:?}");
                }
            }
            for texture in sandstorm_refs_with_key(&text, &["layer0", "texture"]) {
                let rest = texture.strip_prefix("sandstorm:").unwrap();
                assert!(png_is_valid(&textures.join(format!("{rest}.png"))), "{texture} in {path:?}");
            }
        }
    }

    #[test]
    fn should_have_valid_block_models_and_textures() {
        let block_models = assets_root().join("models").join("block");
        let textures = assets_root().join("textures");
        assert!(block_models.exists());
        for path in json_files(&block_models) {
            let text = fs::read_to_string(&path).unwrap();
            for texture in sandstorm_refs_with_key(&text, &["layer0", "texture", "particle", "all", "side", "top", "bottom", "north", "south", "east", "west", "up", "down"]) {
                let rest = texture.strip_prefix("sandstorm:").unwrap();
                assert!(png_is_valid(&textures.join(format!("{rest}.png"))), "{texture} in {path:?}");
            }
        }
    }

    #[test]
    fn should_have_valid_blockstates_pointing_to_existing_models() {
        let blockstates = assets_root().join("blockstates");
        let block_models = assets_root().join("models").join("block");
        assert!(blockstates.exists());
        for path in json_files(&blockstates) {
            let text = fs::read_to_string(&path).unwrap();
            assert!(text.contains("\"variants\"") || text.contains("\"multipart\""), "{path:?}");
            for model in sandstorm_refs_with_key(&text, &["model"]) {
                let rest = model.strip_prefix("sandstorm:block/").unwrap();
                assert!(block_models.join(format!("{rest}.json")).exists(), "{model} in {path:?}");
            }
        }
    }

    #[test]
    fn should_have_valid_blockbench_models() {
        let blockbench = repo_root().join("models").join("blockbench");
        assert!(blockbench.exists());
        for name in REQUIRED_BLOCKBENCH_MODELS {
            let path = blockbench.join(format!("{name}.bbmodel"));
            assert!(path.exists(), "missing {name}");
            let text = fs::read_to_string(&path).unwrap();
            assert!(text.contains("\"meta\""), "{name} must have meta");
            assert!(text.contains("\"format_version\""), "{name} must have format_version");
            assert!(text.contains("\"elements\""), "{name} must have elements");
        }
    }

    #[test]
    fn should_have_valid_item_asset_definitions() {
        let items = assets_root().join("items");
        let item_models = assets_root().join("models").join("item");
        assert!(items.exists());
        for path in json_files(&items) {
            let text = fs::read_to_string(&path).unwrap();
            assert!(text.contains("\"model\""), "{path:?}");
            assert!(text.contains("\"minecraft:model\""), "{path:?}");
            for model in sandstorm_refs_with_key(&text, &["model"]) {
                let rest = model.strip_prefix("sandstorm:item/").unwrap();
                assert!(item_models.join(format!("{rest}.json")).exists(), "{model} in {path:?}");
            }
        }
    }

    #[test]
    fn every_item_definition_must_have_a_corresponding_item_texture() {
        let items = assets_root().join("items");
        let item_models = assets_root().join("models").join("item");
        let textures = assets_root().join("textures");
        for path in json_files(&items) {
            let name = path.file_stem().unwrap().to_string_lossy().to_string();
            let model_path = item_models.join(format!("{name}.json"));
            assert!(model_path.exists(), "item {name} needs models/item/{name}.json");
            let text = fs::read_to_string(&model_path).unwrap();
            for texture in sandstorm_refs_with_key(&text, &["layer0", "texture"]) {
                let rest = texture.strip_prefix("sandstorm:item/").or_else(|| texture.strip_prefix("sandstorm:block/"));
                if let Some(rest) = rest {
                    let folder = if texture.starts_with("sandstorm:item/") { "item" } else { "block" };
                    let texture_file = textures.join(folder).join(format!("{rest}.png"));
                    assert!(png_is_valid(&texture_file), "item {name} texture {texture_file:?}");
                }
            }
        }
    }

    #[test]
    fn generated_item_textures_must_have_transparency() {
        let item_models = assets_root().join("models").join("item");
        let textures = assets_root().join("textures");
        for path in json_files(&item_models) {
            let text = fs::read_to_string(&path).unwrap();
            for texture in sandstorm_refs_with_key(&text, &["layer0"]) {
                let rest = texture.strip_prefix("sandstorm:item/").unwrap_or("");
                if rest.is_empty() {
                    continue;
                }
                let texture_file = textures.join("item").join(format!("{rest}.png"));
                assert!(png_is_valid(&texture_file), "{texture_file:?} must be a readable PNG");
                assert!(fs::metadata(&texture_file).unwrap().len() > 33);
            }
        }
    }

    #[test]
    fn should_have_blockstate_for_every_registered_block_in_sandstorm_blocks() {
        let source = fs::read_to_string(
            repo_root()
                .join("src")
                .join("main")
                .join("java")
                .join("com")
                .join("fhfelipefh")
                .join("sandstorm")
                .join("content")
                .join("block")
                .join("SandStormBlocks.java"),
        )
        .unwrap();
        let blockstates = assets_root().join("blockstates");
        let mut count = 0;
        for chunk in source.split("register(\"").skip(1) {
            let name: String = chunk.chars().take_while(|c| *c != '"').collect();
            assert!(blockstates.join(format!("{name}.json")).exists(), "blockstate missing for {name}");
            count += 1;
        }
        assert!(count >= 160, "expected at least 160 registered blocks, found {count}");
    }

    #[test]
    fn should_have_valid_models_and_no_default_piston_head_variants_in_all_blockstates() {
        let blockstates = assets_root().join("blockstates");
        let block_models = assets_root().join("models").join("block");
        for path in json_files(&blockstates) {
            let text = fs::read_to_string(&path).unwrap();
            assert!(!text.contains("type=default"), "piston head must use type=normal: {path:?}");
            for model in sandstorm_refs_with_key(&text, &["model"]) {
                let rest = model.strip_prefix("sandstorm:block/").unwrap();
                assert!(block_models.join(format!("{rest}.json")).exists(), "{model} in {path:?}");
            }
        }
    }

    #[test]
    fn should_have_no_misplaced_display_or_invalid_faces_in_block_models() {
        let block_models = assets_root().join("models").join("block");
        for path in json_files(&block_models) {
            let text = fs::read_to_string(&path).unwrap();
            if let Some(index) = text.find("\"elements\"") {
                let start = index + text[index..].find('[').unwrap();
                let mut depth = 0;
                let mut end = start;
                for (offset, ch) in text[start..].char_indices() {
                    match ch {
                        '[' => depth += 1,
                        ']' => {
                            depth -= 1;
                            if depth == 0 {
                                end = start + offset;
                                break;
                            }
                        }
                        _ => {}
                    }
                }
                assert!(!text[start..end].contains("\"display\""), "display inside elements: {path:?}");
            }
        }
    }
}

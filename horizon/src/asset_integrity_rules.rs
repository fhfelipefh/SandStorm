#[cfg(test)]
mod asset_integrity_rules {
    use std::fs;
    use std::path::{Path, PathBuf};

    const PNG_HEADER: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
    const BLOCK_FACES: [&str; 6] = ["down", "up", "north", "south", "west", "east"];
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

    #[derive(Clone, Debug, PartialEq)]
    enum Tok {
        Str(String),
        Colon,
        Open(char),
        Close(char),
    }

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
    }

    fn assets_root() -> PathBuf {
        repo_root().join("src").join("main").join("resources").join("assets").join("sandstorm")
    }

    fn models_block_dir() -> PathBuf {
        assets_root().join("models").join("block")
    }

    fn models_item_dir() -> PathBuf {
        assets_root().join("models").join("item")
    }

    fn textures_root() -> PathBuf {
        assets_root().join("textures")
    }

    fn blockstates_dir() -> PathBuf {
        assets_root().join("blockstates")
    }

    fn items_dir() -> PathBuf {
        assets_root().join("items")
    }

    fn read_text(path: &Path) -> String {
        fs::read_to_string(path).unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()))
    }

    fn list_json(dir: &Path) -> Vec<PathBuf> {
        let entries = fs::read_dir(dir).unwrap_or_else(|e| panic!("failed to list {}: {e}", dir.display()));
        let mut files: Vec<PathBuf> = entries
            .map(|entry| entry.expect("readable directory entry").path())
            .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("json"))
            .collect();
        files.sort();
        files
    }

    fn tokenize(text: &str) -> Vec<Tok> {
        let chars: Vec<char> = text.chars().collect();
        let mut toks = Vec::new();
        let mut i = 0;
        while i < chars.len() {
            match chars[i] {
                '"' => {
                    let mut value = String::new();
                    i += 1;
                    while i < chars.len() && chars[i] != '"' {
                        if chars[i] == '\\' && i + 1 < chars.len() {
                            i += 1;
                        }
                        value.push(chars[i]);
                        i += 1;
                    }
                    toks.push(Tok::Str(value));
                }
                ':' => toks.push(Tok::Colon),
                '{' => toks.push(Tok::Open('{')),
                '[' => toks.push(Tok::Open('[')),
                '}' => toks.push(Tok::Close('}')),
                ']' => toks.push(Tok::Close(']')),
                _ => {}
            }
            i += 1;
        }
        toks
    }

    fn parse_json(path: &Path) -> Vec<Tok> {
        let toks = tokenize(&read_text(path));
        let mut stack: Vec<char> = Vec::new();
        for tok in &toks {
            match tok {
                Tok::Open(c) => stack.push(*c),
                Tok::Close(c) => {
                    let expected = if *c == '}' { '{' } else { '[' };
                    assert_eq!(stack.pop(), Some(expected), "unbalanced JSON in {}", path.display());
                }
                Tok::Str(_) | Tok::Colon => {}
            }
        }
        assert!(stack.is_empty(), "unclosed JSON in {}", path.display());
        assert_eq!(toks.first(), Some(&Tok::Open('{')), "JSON root must be an object: {}", path.display());
        toks
    }

    fn inner_of(toks: &[Tok], open: usize) -> &[Tok] {
        let mut depth = 0usize;
        for (offset, tok) in toks[open..].iter().enumerate() {
            match tok {
                Tok::Open(_) => depth += 1,
                Tok::Close(_) => {
                    depth -= 1;
                    if depth == 0 {
                        return &toks[open + 1..open + offset];
                    }
                }
                Tok::Str(_) | Tok::Colon => {}
            }
        }
        panic!("unclosed container in token stream");
    }

    fn members_of<'a>(toks: &'a [Tok], key: &str, open: char) -> Vec<&'a [Tok]> {
        let mut found = Vec::new();
        for i in 0..toks.len().saturating_sub(2) {
            if toks[i] == Tok::Str(key.to_string()) && toks[i + 1] == Tok::Colon && toks[i + 2] == Tok::Open(open) {
                found.push(inner_of(toks, i + 2));
            }
        }
        found
    }

    fn has_member(toks: &[Tok], key: &str) -> bool {
        toks.windows(2).any(|w| w[0] == Tok::Str(key.to_string()) && w[1] == Tok::Colon)
    }

    fn first_str_value(toks: &[Tok], key: &str) -> Option<String> {
        toks.windows(3).find_map(|w| match (&w[0], &w[1], &w[2]) {
            (Tok::Str(k), Tok::Colon, Tok::Str(v)) if k.as_str() == key => Some(v.clone()),
            _ => None,
        })
    }

    fn all_str_pairs(toks: &[Tok]) -> Vec<(String, String)> {
        toks.windows(3)
            .filter_map(|w| match (&w[0], &w[1], &w[2]) {
                (Tok::Str(k), Tok::Colon, Tok::Str(v)) => Some((k.clone(), v.clone())),
                _ => None,
            })
            .collect()
    }

    fn direct_keys(inner: &[Tok]) -> Vec<String> {
        let mut keys = Vec::new();
        let mut depth = 0i32;
        for (i, tok) in inner.iter().enumerate() {
            match tok {
                Tok::Open(_) => depth += 1,
                Tok::Close(_) => depth -= 1,
                Tok::Str(key) => {
                    if depth == 0 && inner.get(i + 1) == Some(&Tok::Colon) {
                        keys.push(key.clone());
                    }
                }
                Tok::Colon => {}
            }
        }
        keys
    }

    fn registered_names(source: &str) -> Vec<String> {
        let mut names = Vec::new();
        let mut rest = source;
        while let Some(pos) = rest.find("register(") {
            rest = &rest[pos + "register(".len()..];
            if let Some(after_quote) = rest.trim_start().strip_prefix('"') {
                if let Some(end) = after_quote.find('"') {
                    names.push(after_quote[..end].to_string());
                    rest = &after_quote[end + 1..];
                }
            }
        }
        names
    }

    fn assert_png(path: &Path) {
        let bytes = fs::read(path).unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
        assert!(bytes.starts_with(&PNG_HEADER), "invalid PNG header: {}", path.display());
    }

    fn assert_sandstorm_textures(toks: &[Tok], source: &Path) {
        for textures in members_of(toks, "textures", '{') {
            for (_, value) in all_str_pairs(textures) {
                if let Some(rel) = value.strip_prefix("sandstorm:") {
                    let texture = textures_root().join(format!("{rel}.png"));
                    assert!(texture.exists(), "Referenced texture must exist: {} (from {})", texture.display(), source.display());
                    assert_png(&texture);
                }
            }
        }
    }

    fn assert_block_model_refs(toks: &[Tok], source: &Path) {
        for (key, value) in all_str_pairs(toks) {
            if key == "model" {
                assert!(value.starts_with("sandstorm:block/"), "Model must reference sandstorm:block/: {value} (from {})", source.display());
                let rel = &value["sandstorm:block/".len()..];
                let resolved = models_block_dir().join(format!("{rel}.json"));
                assert!(resolved.exists(), "Referenced block model does not exist: {} (from {})", resolved.display(), source.display());
            }
        }
    }

    fn item_texture_file(texture_ref: &str) -> Option<PathBuf> {
        if let Some(rel) = texture_ref.strip_prefix("sandstorm:item/") {
            Some(textures_root().join("item").join(format!("{rel}.png")))
        } else {
            texture_ref
                .strip_prefix("sandstorm:block/")
                .map(|rel| textures_root().join("block").join(format!("{rel}.png")))
        }
    }

    #[test]
    fn should_have_valid_json_and_referenced_pngs_for_item_models() {
        let dir = models_item_dir();
        assert!(dir.exists());
        for path in list_json(&dir) {
            let toks = parse_json(&path);
            if let Some(parent) = first_str_value(&toks, "parent") {
                if let Some(rel) = parent.strip_prefix("sandstorm:block/") {
                    let block_model = models_block_dir().join(format!("{rel}.json"));
                    assert!(block_model.exists(), "Referenced block model must exist: {}", block_model.display());
                }
            }
            assert_sandstorm_textures(&toks, &path);
        }
    }

    #[test]
    fn should_have_valid_block_models_and_textures() {
        let dir = models_block_dir();
        assert!(dir.exists());
        for path in list_json(&dir) {
            let toks = parse_json(&path);
            assert_sandstorm_textures(&toks, &path);
        }
    }

    #[test]
    fn should_have_valid_blockstates_pointing_to_existing_models() {
        let dir = blockstates_dir();
        assert!(dir.exists());
        for path in list_json(&dir) {
            let toks = parse_json(&path);
            assert!(
                has_member(&toks, "variants") || has_member(&toks, "multipart"),
                "Blockstate must have variants or multipart: {}",
                path.display()
            );
            assert_block_model_refs(&toks, &path);
        }
    }

    #[test]
    fn should_have_valid_blockbench_models() {
        let dir = repo_root().join("models").join("blockbench");
        assert!(dir.exists());
        for name in REQUIRED_BLOCKBENCH_MODELS {
            let path = dir.join(format!("{name}.bbmodel"));
            assert!(path.exists(), "Blockbench model must exist: {name}");
            let toks = parse_json(&path);
            let meta = members_of(&toks, "meta", '{');
            assert!(!meta.is_empty(), "Blockbench model must have meta: {name}");
            assert!(has_member(meta[0], "format_version"), "Format version required: {name}");
            let elements = members_of(&toks, "elements", '[');
            assert!(
                !elements.is_empty() && elements[0].iter().any(|t| matches!(t, Tok::Open(_))),
                "Model must have elements: {name}"
            );
        }
    }

    #[test]
    fn should_have_valid_item_asset_definitions() {
        let dir = items_dir();
        assert!(dir.exists());
        for path in list_json(&dir) {
            let toks = parse_json(&path);
            assert!(has_member(&toks, "model"), "Item definition must have model property: {}", path.display());
            let model = members_of(&toks, "model", '{');
            assert!(!model.is_empty(), "Model must be an object: {}", path.display());
            assert_eq!(
                first_str_value(model[0], "type").as_deref(),
                Some("minecraft:model"),
                "Model must specify type: {}",
                path.display()
            );
            let target = first_str_value(model[0], "model").unwrap_or_default();
            assert!(target.starts_with("sandstorm:item/"), "Item model must reference sandstorm:item/: {}", path.display());
            let rel = &target["sandstorm:item/".len()..];
            let resolved = models_item_dir().join(format!("{rel}.json"));
            assert!(resolved.exists(), "Referenced item model must exist on disk: {}", resolved.display());
        }
    }

    #[test]
    fn every_item_definition_must_have_a_corresponding_item_texture() {
        assert!(textures_root().join("item").exists());
        for path in list_json(&items_dir()) {
            let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or_default().to_string();
            let model_path = models_item_dir().join(format!("{name}.json"));
            assert!(model_path.exists(), "Item '{name}' must have models/item/{name}.json");

            let toks = parse_json(&model_path);
            let mut has_resolved_texture = false;
            for textures in members_of(&toks, "textures", '{') {
                let texture_ref = first_str_value(textures, "layer0").or_else(|| first_str_value(textures, "texture"));
                if let Some(texture_file) = texture_ref.and_then(|r| item_texture_file(&r)) {
                    assert!(texture_file.exists(), "Item '{name}' -> missing texture: {}", texture_file.display());
                    assert_png(&texture_file);
                    has_resolved_texture = true;
                }
            }

            let parent = first_str_value(&toks, "parent").unwrap_or_default();
            let uses_block_parent = parent.starts_with("sandstorm:block/");
            let uses_vanilla_parent = parent.starts_with("minecraft:item/") || parent.starts_with("minecraft:block/");
            let has_inline_elements = has_member(&toks, "elements");
            assert!(
                has_resolved_texture || uses_block_parent || uses_vanilla_parent || has_inline_elements,
                "Item '{name}' has no resolved texture, no valid parent and no 3D elements"
            );
        }
    }

    #[test]
    fn should_have_blockstate_for_every_registered_block_in_sand_storm_blocks() {
        let source = repo_root()
            .join("src")
            .join("main")
            .join("java")
            .join("com")
            .join("fhfelipefh")
            .join("sandstorm")
            .join("content")
            .join("block")
            .join("SandStormBlocks.java");
        let names = registered_names(&read_text(&source));
        for name in &names {
            let blockstate = blockstates_dir().join(format!("{name}.json"));
            assert!(blockstate.exists(), "Blockstate JSON missing for registered block: {name}");
        }
        assert!(names.len() >= 160, "expected at least 160 registered blocks, found {}", names.len());
    }

    #[test]
    fn should_have_valid_models_and_no_default_piston_head_variants_in_all_blockstates() {
        for path in list_json(&blockstates_dir()) {
            let toks = parse_json(&path);
            for variants in members_of(&toks, "variants", '{') {
                for key in direct_keys(variants) {
                    assert!(
                        !key.contains("type=default"),
                        "Piston head variant must use type=normal, not type=default: {}",
                        path.display()
                    );
                }
            }
            assert_block_model_refs(&toks, &path);
        }
    }

    #[test]
    fn should_have_no_misplaced_display_or_invalid_faces_in_block_models() {
        for path in list_json(&models_block_dir()) {
            let toks = parse_json(&path);
            for elements in members_of(&toks, "elements", '[') {
                assert!(!has_member(elements, "display"), "Block model element must not contain display: {}", path.display());
                for faces in members_of(elements, "faces", '{') {
                    for face in direct_keys(faces) {
                        assert!(BLOCK_FACES.contains(&face.as_str()), "Invalid face key '{face}' in model: {}", path.display());
                    }
                }
            }
        }
    }
}

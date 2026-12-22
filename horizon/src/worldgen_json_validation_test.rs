#[cfg(test)]
mod worldgen_json_validation_rules {
    use std::fs;
    use std::path::{Path, PathBuf};

    #[derive(Debug, Clone, PartialEq)]
    enum Json {
        Null,
        Bool(bool),
        Num(f64),
        Str(String),
        Arr(Vec<Json>),
        Obj(Vec<(String, Json)>),
    }

    impl Json {
        fn get(&self, key: &str) -> Option<&Json> {
            match self {
                Json::Obj(entries) => entries.iter().find(|(k, _)| k == key).map(|(_, v)| v),
                _ => None,
            }
        }

        fn has(&self, key: &str) -> bool {
            self.get(key).is_some()
        }

        fn as_str(&self) -> Option<&str> {
            match self {
                Json::Str(s) => Some(s),
                _ => None,
            }
        }
    }

    struct Parser<'a> {
        bytes: &'a [u8],
        pos: usize,
    }

    impl<'a> Parser<'a> {
        fn new(text: &'a str) -> Self {
            Self { bytes: text.as_bytes(), pos: 0 }
        }

        fn skip_ws(&mut self) {
            while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
                self.pos += 1;
            }
        }

        fn peek(&self) -> Option<u8> {
            self.bytes.get(self.pos).copied()
        }

        fn expect(&mut self, byte: u8) -> Result<(), String> {
            self.skip_ws();
            if self.peek() == Some(byte) {
                self.pos += 1;
                Ok(())
            } else {
                Err(format!("expected '{}' at {}", byte as char, self.pos))
            }
        }

        fn parse_value(&mut self) -> Result<Json, String> {
            self.skip_ws();
            match self.peek() {
                Some(b'{') => self.parse_object(),
                Some(b'[') => self.parse_array(),
                Some(b'"') => self.parse_string().map(Json::Str),
                Some(b't') | Some(b'f') | Some(b'n') => self.parse_literal(),
                Some(c) if c == b'-' || c.is_ascii_digit() => self.parse_number(),
                other => Err(format!("unexpected {:?} at {}", other.map(|b| b as char), self.pos)),
            }
        }

        fn parse_object(&mut self) -> Result<Json, String> {
            self.expect(b'{')?;
            let mut entries = Vec::new();
            self.skip_ws();
            if self.peek() == Some(b'}') {
                self.pos += 1;
                return Ok(Json::Obj(entries));
            }
            loop {
                self.skip_ws();
                let key = self.parse_string()?;
                self.expect(b':')?;
                let value = self.parse_value()?;
                entries.push((key, value));
                self.skip_ws();
                match self.peek() {
                    Some(b',') => self.pos += 1,
                    Some(b'}') => {
                        self.pos += 1;
                        return Ok(Json::Obj(entries));
                    }
                    _ => return Err(format!("bad object at {}", self.pos)),
                }
            }
        }

        fn parse_array(&mut self) -> Result<Json, String> {
            self.expect(b'[')?;
            let mut items = Vec::new();
            self.skip_ws();
            if self.peek() == Some(b']') {
                self.pos += 1;
                return Ok(Json::Arr(items));
            }
            loop {
                items.push(self.parse_value()?);
                self.skip_ws();
                match self.peek() {
                    Some(b',') => self.pos += 1,
                    Some(b']') => {
                        self.pos += 1;
                        return Ok(Json::Arr(items));
                    }
                    _ => return Err(format!("bad array at {}", self.pos)),
                }
            }
        }

        fn parse_string(&mut self) -> Result<String, String> {
            self.skip_ws();
            if self.peek() != Some(b'"') {
                return Err(format!("expected string at {}", self.pos));
            }
            self.pos += 1;
            let mut out = String::new();
            loop {
                let Some(c) = self.peek() else {
                    return Err("unterminated string".to_string());
                };
                self.pos += 1;
                match c {
                    b'"' => return Ok(out),
                    b'\\' => {
                        let Some(esc) = self.peek() else {
                            return Err("bad escape".to_string());
                        };
                        self.pos += 1;
                        match esc {
                            b'n' => out.push('\n'),
                            b'r' => out.push('\r'),
                            b't' => out.push('\t'),
                            b'b' => out.push('\u{8}'),
                            b'f' => out.push('\u{c}'),
                            b'u' => {
                                let hex = std::str::from_utf8(&self.bytes[self.pos..self.pos + 4]).map_err(|e| e.to_string())?;
                                let code = u32::from_str_radix(hex, 16).map_err(|e| e.to_string())?;
                                out.push(char::from_u32(code).unwrap_or('\u{fffd}'));
                                self.pos += 4;
                            }
                            other => out.push(other as char),
                        }
                    }
                    _ => {
                        let start = self.pos - 1;
                        let mut end = self.pos;
                        while end < self.bytes.len() && self.bytes[end] != b'"' && self.bytes[end] != b'\\' {
                            end += 1;
                        }
                        out.push_str(std::str::from_utf8(&self.bytes[start..end]).map_err(|e| e.to_string())?);
                        self.pos = end;
                    }
                }
            }
        }

        fn parse_number(&mut self) -> Result<Json, String> {
            let start = self.pos;
            while self.pos < self.bytes.len() && (self.bytes[self.pos] == b'-' || self.bytes[self.pos] == b'+' || self.bytes[self.pos] == b'.' || self.bytes[self.pos] == b'e' || self.bytes[self.pos] == b'E' || self.bytes[self.pos].is_ascii_digit()) {
                self.pos += 1;
            }
            let text = std::str::from_utf8(&self.bytes[start..self.pos]).map_err(|e| e.to_string())?;
            text.parse::<f64>().map(Json::Num).map_err(|e| e.to_string())
        }

        fn parse_literal(&mut self) -> Result<Json, String> {
            for (word, value) in [("true", Json::Bool(true)), ("false", Json::Bool(false)), ("null", Json::Null)] {
                if self.bytes[self.pos..].starts_with(word.as_bytes()) {
                    self.pos += word.len();
                    return Ok(value);
                }
            }
            Err(format!("bad literal at {}", self.pos))
        }
    }

    fn parse_document(text: &str) -> Result<Json, String> {
        let mut parser = Parser::new(text);
        let value = parser.parse_value()?;
        parser.skip_ws();
        if parser.pos != parser.bytes.len() {
            return Err(format!("trailing content at {}", parser.pos));
        }
        Ok(value)
    }

    fn collect_json_files(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                collect_json_files(&path, out);
            } else if path.extension().is_some_and(|e| e == "json") {
                out.push(path);
            }
        }
    }

    fn validate_worldgen_json(path: &Path) {
        let display = path.display().to_string();
        let content = fs::read_to_string(path).unwrap_or_else(|e| panic!("Failed to parse JSON file: {display} - {e}"));
        let element = parse_document(&content).unwrap_or_else(|e| panic!("Failed to parse JSON file: {display} - {e}"));
        if !matches!(element, Json::Obj(_)) {
            return;
        }

        if display.contains("configured_feature") {
            panic!("File {display} is located in legacy 'configured_feature' directory, which is not loaded in Minecraft 26.3! Use 'worldgen/feature' instead.");
        }
        if display.contains("worldgen") && display.contains("feature") && !display.contains("placed_feature") {
            assert!(!element.has("config"), "File {display} must NOT have a 'config' wrapper in Minecraft 26.3. Properties must be at the root.");
        }
        if let Some(Json::Arr(targets)) = element.get("targets") {
            assert!(!targets.is_empty(), "Targets list cannot be empty in {display}");
            for target in targets {
                assert!(matches!(target, Json::Obj(_)), "Target element must be an object in {display}");
                let state = target.get("state").unwrap_or_else(|| panic!("Target must specify state in {display}"));
                if let Json::Obj(_) = state {
                    assert!(state.has("id"), "Target state must specify 'id' in {display}");
                    assert!(!state.has("Name"), "Target state must not use legacy 'Name' in {display}");
                }
            }
        }
        if element.has("placement") {
            assert!(element.has("feature"), "Placed feature must specify 'feature' in {display}");
            let feature = element.get("feature").and_then(Json::as_str).unwrap_or("");
            assert!(feature.starts_with("sandstorm:"), "Feature reference must start with 'sandstorm:' in {display}");
            match element.get("placement") {
                Some(Json::Arr(modifiers)) => assert!(!modifiers.is_empty(), "Placement modifiers cannot be empty in {display}"),
                _ => panic!("Placement modifiers cannot be empty in {display}"),
            }
        }
    }

    #[test]
    fn test_worldgen_json_files_strict_schema() {
        let data_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("src/main/resources/data/sandstorm");
        if !data_dir.exists() {
            return;
        }
        let mut files = Vec::new();
        collect_json_files(&data_dir, &mut files);
        for file in files {
            validate_worldgen_json(&file);
        }
    }
}

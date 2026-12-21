use std::collections::BTreeMap;

use crate::error::{NbError, Result};

/// Minimal recursive-descent parser for Valve KeyValues (VDF/ACF). It supports
/// quoted strings, bare tokens, nested objects, `//` comments and the usual
/// backslash escapes. It intentionally ignores filesystem side effects.
#[derive(Debug, Clone, PartialEq)]
pub enum VdfValue {
    String(String),
    Object(VdfObject),
}

pub type VdfObject = BTreeMap<String, VdfValue>;

impl VdfValue {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value),
            Self::Object(_) => None,
        }
    }

    pub fn as_object(&self) -> Option<&VdfObject> {
        match self {
            Self::String(_) => None,
            Self::Object(object) => Some(object),
        }
    }
}

pub fn parse(text: &str) -> Result<VdfObject> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut parser = Parser {
        chars: text.char_indices().collect(),
        position: 0,
    };
    parser.skip_trivia();
    let object = parser.parse_object(None)?;
    parser.skip_trivia();
    if parser.position < parser.chars.len() {
        return Err(NbError::new(
            crate::error::codes::JSON_FAILURE,
            "unexpected trailing content in VDF document",
        ));
    }
    Ok(object)
}

struct Parser {
    chars: Vec<(usize, char)>,
    position: usize,
}

impl Parser {
    fn skip_trivia(&mut self) {
        loop {
            while let Some((_, ch)) = self.chars.get(self.position) {
                if ch.is_whitespace() {
                    self.position += 1;
                } else {
                    break;
                }
            }
            if self.position >= self.chars.len() {
                return;
            }
            let rest = self.remaining_text();
            if rest.starts_with("//") {
                while let Some((_, ch)) = self.chars.get(self.position).copied() {
                    self.position += 1;
                    if ch == '\n' {
                        break;
                    }
                }
                continue;
            }
            return;
        }
    }

    fn remaining_text(&self) -> String {
        self.chars[self.position..]
            .iter()
            .map(|(_, ch)| *ch)
            .collect()
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.position).map(|(_, ch)| *ch)
    }

    fn parse_object(&mut self, terminator: Option<char>) -> Result<VdfObject> {
        let mut object = VdfObject::new();
        loop {
            self.skip_trivia();
            match self.peek() {
                None => {
                    if terminator.is_some() {
                        return Err(NbError::new(
                            crate::error::codes::JSON_FAILURE,
                            "unterminated VDF object",
                        ));
                    }
                    break;
                }
                Some('}') => {
                    if terminator == Some('}') {
                        self.position += 1;
                        break;
                    }
                    return Err(NbError::new(
                        crate::error::codes::JSON_FAILURE,
                        "unexpected '}' in VDF document",
                    ));
                }
                Some(_) => {}
            }

            let key = self.parse_atom()?;
            self.skip_trivia();
            let value = match self.peek() {
                Some('{') => {
                    self.position += 1;
                    VdfValue::Object(self.parse_object(Some('}'))?)
                }
                Some(_) => VdfValue::String(self.parse_atom()?),
                None => {
                    return Err(NbError::new(
                        crate::error::codes::JSON_FAILURE,
                        format!("missing value for VDF key '{key}'"),
                    ));
                }
            };
            object.insert(key, value);
        }
        Ok(object)
    }

    fn parse_atom(&mut self) -> Result<String> {
        self.skip_trivia();
        match self.peek() {
            Some('"') => self.parse_quoted(),
            Some('{') | Some('}') => Err(NbError::new(
                crate::error::codes::JSON_FAILURE,
                "unexpected brace where a token was expected",
            )),
            Some(_) => {
                let mut value = String::new();
                while let Some(ch) = self.peek() {
                    if ch.is_whitespace() || ch == '{' || ch == '}' || ch == '"' {
                        break;
                    }
                    value.push(ch);
                    self.position += 1;
                }
                if value.is_empty() {
                    Err(NbError::new(
                        crate::error::codes::JSON_FAILURE,
                        "empty VDF token",
                    ))
                } else {
                    Ok(value)
                }
            }
            None => Err(NbError::new(
                crate::error::codes::JSON_FAILURE,
                "unexpected end of VDF document",
            )),
        }
    }

    fn parse_quoted(&mut self) -> Result<String> {
        self.position += 1; // opening quote
        let mut value = String::new();
        while let Some(ch) = self.peek() {
            self.position += 1;
            match ch {
                '"' => return Ok(value),
                '\\' => {
                    let escaped = self.peek().ok_or_else(|| {
                        NbError::new(
                            crate::error::codes::JSON_FAILURE,
                            "unterminated escape in VDF string",
                        )
                    })?;
                    self.position += 1;
                    value.push(match escaped {
                        'n' => '\n',
                        't' => '\t',
                        '\\' => '\\',
                        '"' => '"',
                        other => other,
                    });
                }
                other => value.push(other),
            }
        }
        Err(NbError::new(
            crate::error::codes::JSON_FAILURE,
            "unterminated quoted string in VDF document",
        ))
    }
}

/// Read a string field from an ACF-style flat object.
pub fn string_field<'a>(object: &'a VdfObject, key: &str) -> Option<&'a str> {
    object.get(key).and_then(VdfValue::as_str)
}

/// Read an unsigned integer field from an ACF-style flat object.
pub fn u32_field(object: &VdfObject, key: &str) -> Option<u32> {
    string_field(object, key)?.parse().ok()
}

pub fn u64_field(object: &VdfObject, key: &str) -> Option<u64> {
    string_field(object, key)?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nested_library_folders() {
        let text = r#"
            "libraryfolders"
            {
                "0"
                {
                    "path" "D:\\SteamLibrary"
                    "label" ""
                    "apps" { "730" "123" }
                }
                // a comment
                "1"
                {
                    "path" "/e/SteamLibrary"
                }
            }
        "#;
        let object = parse(text).unwrap();
        let libraries = object.get("libraryfolders").unwrap().as_object().unwrap();
        assert_eq!(libraries.len(), 2);
        let first = libraries.get("0").unwrap().as_object().unwrap();
        assert_eq!(string_field(first, "path"), Some("D:\\SteamLibrary"));
    }

    #[test]
    fn parses_app_manifest() {
        let text = "\"AppState\"\n{\n  \"appid\" \"739630\"\n  \"name\" \"Phasmophobia\"\n  \"StateFlags\" \"4\"\n}\n";
        let object = parse(text).unwrap();
        let state = object.get("AppState").unwrap().as_object().unwrap();
        assert_eq!(u32_field(state, "StateFlags"), Some(4));
        assert_eq!(string_field(state, "name"), Some("Phasmophobia"));
    }
}

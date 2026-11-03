//! The translator credits of a language. spec: data.translations.001 C1.

use std::path::Path;

use super::json::{JsonValue, read_object};

/// The file with the translators' names, in every language folder.
const CREDITS_FILE: &str = "Credits_Translator.json";
const TRANSLATOR_KEY: &str = "Translator";

/// C1: the translators of a language, one per line of the text; empty when the text is empty or the file is missing.
pub fn translator_credits(game_root: &Path, language: &str) -> Vec<String> {
    let path = game_root.join(language).join(CREDITS_FILE);
    let Ok(bytes) = std::fs::read(path) else {
        return Vec::new();
    };
    let Ok(pairs) = read_object(&String::from_utf8_lossy(&bytes)) else {
        return Vec::new();
    };
    let text = pairs.into_iter().find_map(|(key, value)| match value {
        JsonValue::Text(text) if key == TRANSLATOR_KEY => Some(text),
        _ => None,
    });
    split_lines(&text.unwrap_or_default())
}

/// Lines split at line feeds; empty lines at the end are dropped.
fn split_lines(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_split_at_line_feeds_and_trailing_empties_go() {
        assert_eq!(split_lines("A\nB\n"), ["A", "B"]);
        assert_eq!(split_lines(" "), [" "]);
        assert!(split_lines("").is_empty());
    }

    #[test]
    fn a_missing_folder_has_no_credits() {
        assert!(translator_credits(Path::new("/nonexistent"), "FR").is_empty());
    }
}

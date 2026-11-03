//! Sandbox options that mods declare in `sandbox-options.txt`. spec: data.options.sandbox.001 M1 to M4.

use crate::script::{Entry, clean_script_text, split_entry};

use super::java_text::parse_decimal;
use super::option::{OptionDef, OptionKind, OptionValue};

/// The only file version the reader accepts (M1).
const SUPPORTED_FILE_VERSION: &str = "1";
/// The block word, compared ignoring letter case (M1).
const OPTION_WORD: &str = "option";

/// What one mod file declares.
#[derive(Debug, Clone, Default)]
pub struct ModOptionFile {
    /// The accepted options in file order.
    pub options: Vec<OptionDef>,
    /// One line per skipped block or stopped read, as the game logs them.
    pub problems: Vec<String>,
}

/// M3: the game stops at start when a mod option is inconsistent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FatalModOption {
    pub option: String,
    pub reason: &'static str,
}

/// Reads one mod's option file. Skipped blocks are listed in `problems`; a bad file version or block word ends
/// the reading of the file and keeps the options before it (M1).
pub fn read_mod_option_file(text: &str) -> Result<ModOptionFile, FatalModOption> {
    let cleaned = clean_script_text(text);
    let mut file = ModOptionFile::default();
    let mut version: Option<String> = None;
    let mut first_block = true;
    let mut rest: &str = &cleaned;
    while let Some(open) = rest.find('{') {
        let (leading, header) = split_leading_entries(&rest[..open]);
        for entry in leading {
            if let Entry::KeyValue {
                key: "VERSION",
                value,
            } = split_entry(entry)
            {
                version = Some(value.to_owned());
            }
        }
        let Some(close) = rest[open..].find('}') else {
            file.problems.push("unterminated option block".to_owned());
            break;
        };
        let body = &rest[open + 1..open + close];
        rest = &rest[open + close + 1..];
        if first_block && version.as_deref() != Some(SUPPORTED_FILE_VERSION) {
            file.problems
                .push("missing or unsupported VERSION".to_owned());
            break;
        }
        first_block = false;
        let Some(id) = option_id(header) else {
            file.problems
                .push(format!("unknown block \"{}\"", header.trim()));
            break;
        };
        match build_option(id, body)? {
            Ok(def) => file.options.push(def),
            Err(problem) => file.problems.push(format!("option {id}: {problem}")),
        }
    }
    Ok(file)
}

/// The pieces of the text before a `{`: entries ending in commas, then the block header.
fn split_leading_entries(before_brace: &str) -> (Vec<&str>, &str) {
    let mut pieces: Vec<&str> = before_brace.split(',').collect();
    let header = pieces.pop().unwrap_or("");
    (pieces, header)
}

/// The option name when the header is `option <name>` (any case); `None` for another word.
fn option_id(header: &str) -> Option<&str> {
    let header = header.trim_matches(|c: char| c <= ' ');
    let (word, name) = header.split_once([' ', '\t', '\n']).unwrap_or((header, ""));
    word.eq_ignore_ascii_case(OPTION_WORD)
        .then(|| name.trim_matches(|c: char| c <= ' '))
}

/// The keys of one block (M2); the last repetition of a key wins.
#[derive(Default)]
struct BlockKeys<'t> {
    pairs: Vec<(&'t str, &'t str)>,
}

impl<'t> BlockKeys<'t> {
    fn read(body: &'t str) -> BlockKeys<'t> {
        let pairs = body
            .split(',')
            .filter_map(|piece| match split_entry(piece) {
                Entry::KeyValue { key, value } => Some((key, value)),
                Entry::NoValue(_) => None,
            })
            .collect();
        BlockKeys { pairs }
    }

    fn get(&self, key: &str) -> Option<&'t str> {
        self.pairs
            .iter()
            .rev()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| *v)
    }
}

/// Builds the option of a block: `Ok(Err(problem))` for a skipped block, `Err` for a fatal one.
fn build_option(id: &str, body: &str) -> Result<Result<OptionDef, &'static str>, FatalModOption> {
    if id.is_empty() {
        return Ok(Err("blank name"));
    }
    let keys = BlockKeys::read(body);
    let Some(kind) = keys.get("type").and_then(kind_of) else {
        return Ok(Err("unknown type"));
    };
    let Some(numbers) = read_numbers(kind, &keys) else {
        return Ok(Err("missing or unreadable value"));
    };
    let def = assemble(id, kind, &keys, numbers);
    check_consistency(&def)?;
    Ok(Ok(def))
}

fn kind_of(word: &str) -> Option<OptionKind> {
    match word {
        "boolean" | "integer" | "double" | "enum" | "string" => OptionKind::from_table_name(word),
        _ => None,
    }
}

struct Numbers {
    min: f64,
    max: f64,
    num_values: u32,
    default: OptionValue,
}

/// M2: the keys a kind needs, parsed. `None` when one is missing or does not parse.
fn read_numbers(kind: OptionKind, keys: &BlockKeys<'_>) -> Option<Numbers> {
    let default_text = keys.get("default")?;
    let none = |default| Numbers {
        min: 0.0,
        max: 0.0,
        num_values: 0,
        default,
    };
    match kind {
        OptionKind::Boolean => Some(none(OptionValue::Boolean(
            default_text.eq_ignore_ascii_case("true"),
        ))),
        OptionKind::String | OptionKind::Text => {
            Some(none(OptionValue::Text(default_text.to_owned())))
        }
        OptionKind::Integer => {
            let (min, max) = (whole(keys.get("min")?)?, whole(keys.get("max")?)?);
            let default = whole(default_text)?;
            Some(Numbers {
                min: min as f64,
                max: max as f64,
                num_values: 0,
                default: OptionValue::Whole(default),
            })
        }
        OptionKind::Double => {
            let (min, max) = (
                parse_decimal(keys.get("min")?)?,
                parse_decimal(keys.get("max")?)?,
            );
            let default = parse_decimal(default_text)?;
            Some(Numbers {
                min,
                max,
                num_values: 0,
                default: OptionValue::Double(default),
            })
        }
        OptionKind::Enum => {
            let count = whole(keys.get("numValues")?)?;
            let default = whole(default_text)?;
            if count <= 0 || default <= 0 {
                return None;
            }
            Some(Numbers {
                min: 1.0,
                max: count as f64,
                num_values: u32::try_from(count).ok()?,
                default: OptionValue::Whole(default),
            })
        }
    }
}

fn whole(text: &str) -> Option<i64> {
    text.trim().parse().ok()
}

fn assemble(id: &str, kind: OptionKind, keys: &BlockKeys<'_>, numbers: Numbers) -> OptionDef {
    let (table, short_name) = OptionDef::split_name(id);
    let translation = keys.get("translation").unwrap_or(&short_name).to_owned();
    let value_translation = keys
        .get("valueTranslation")
        .unwrap_or(&translation)
        .to_owned();
    OptionDef {
        name: id.to_owned(),
        table,
        short_name,
        kind,
        default: numbers.default,
        min: numbers.min,
        max: numbers.max,
        num_values: numbers.num_values,
        page: keys.get("page").map(str::to_owned),
        name_key: format!("Sandbox_{translation}"),
        value_key: format!("Sandbox_{value_translation}_option"),
        custom: true,
    }
}

/// M3: a default outside its range, or a minimum above the maximum, stops the game.
fn check_consistency(def: &OptionDef) -> Result<(), FatalModOption> {
    let fatal = |reason| FatalModOption {
        option: def.name.clone(),
        reason,
    };
    if !matches!(
        def.kind,
        OptionKind::Integer | OptionKind::Double | OptionKind::Enum
    ) {
        return Ok(());
    }
    if def.min > def.max {
        return Err(fatal("minimum above maximum"));
    }
    let default = match &def.default {
        OptionValue::Whole(n) => *n as f64,
        OptionValue::Double(d) => *d,
        _ => return Ok(()),
    };
    if default < def.min || default > def.max {
        return Err(fatal("default outside the range"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(file: &ModOptionFile) -> Vec<&str> {
        file.options.iter().map(|o| o.name.as_str()).collect()
    }

    #[test]
    fn reads_every_kind_and_skips_blocks_missing_a_needed_key() {
        let text = "VERSION = 1,\n\noption A.B\n{\n type = integer,\n min = 1,\n max = 10,\n default = 5,\n page = P,\n}\n\
                    option A.NoDefault { type = boolean, }\n\
                    Option A.E { type = enum, numValues = 3, default = 2, valueTranslation = V, }\n\
                    option A.T { type = Boolean, default = true, }\n\
                    option Top { type = string, default = hello world, }";
        let file = read_mod_option_file(text).unwrap();
        assert_eq!(names(&file), ["A.B", "A.E", "Top"]);
        assert_eq!(file.options[0].table.as_deref(), Some("A"));
        assert_eq!(file.options[0].page.as_deref(), Some("P"));
        assert_eq!(file.options[1].value_key, "Sandbox_V_option");
        assert_eq!(file.options[1].name_key, "Sandbox_E");
        assert_eq!(
            file.options[2].default,
            OptionValue::Text("hello world".to_owned())
        );
        assert_eq!(file.problems.len(), 2);
    }

    #[test]
    fn a_missing_or_wrong_version_or_an_unknown_block_word_ends_the_file() {
        for text in [
            "option A { type = boolean, default = true, }",
            "VERSION = 2,\noption A { type = boolean, default = true, }",
        ] {
            assert!(read_mod_option_file(text).unwrap().options.is_empty());
        }
        let file = read_mod_option_file(
            "VERSION = 1,\noption A { type = boolean, default = true, }\nthing B { }\noption C { type = boolean, default = true, }",
        )
        .unwrap();
        assert_eq!(names(&file), ["A"]);
    }

    #[test]
    fn inconsistent_numbers_are_fatal() {
        for body in [
            "type = integer, min = 1, max = 5, default = 9,",
            "type = integer, min = 5, max = 1, default = 3,",
            "type = enum, numValues = 3, default = 4,",
            "type = double, min = 0, max = 1, default = 2,",
        ] {
            let text = format!("VERSION = 1,\noption X {{ {body} }}");
            assert!(read_mod_option_file(&text).is_err(), "{body}");
        }
    }

    #[test]
    fn broken_text_never_panics() {
        for text in [
            "",
            "{",
            "}{",
            "VERSION",
            "option {",
            ",,,{,}",
            "option X { type = integer, min = a, }",
        ] {
            let _ = read_mod_option_file(text);
        }
    }
}

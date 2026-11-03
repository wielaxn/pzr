//! The lenient JSON object reader of the translation files. spec: data.translations.001 R3.
//!
//! It accepts what the game's reader accepts: single-quoted and unquoted keys and values, `;` between pairs, a
//! trailing comma and text after the closing brace; it rejects a byte order mark, comments, a repeated key, a raw line
//! break inside a text, `=` for `:`, and a text that does not start with `{`. Values that are not text are read (so
//! the file can be judged) and reported as such.

/// A value in a translation file.
#[derive(Debug, Clone, PartialEq)]
pub enum JsonValue {
    Text(String),
    Boolean,
    Null,
    Number,
    List,
    Object,
}

/// Why a file is not a readable object (a load error).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonError(pub String);

/// Characters that end an unquoted word.
const UNQUOTED_END: &str = ",:]}/\\\"[{;=#";
/// The end of the text, as the reader sees it.
const END: char = '\0';

/// Reads the top-level object: pairs in file order.
pub fn read_object(text: &str) -> Result<Vec<(String, JsonValue)>, JsonError> {
    let mut reader = Reader {
        chars: text.chars().collect(),
        at: 0,
    };
    reader.object()
}

struct Reader {
    chars: Vec<char>,
    at: usize,
}

impl Reader {
    fn next(&mut self) -> char {
        let c = self.chars.get(self.at).copied().unwrap_or(END);
        self.at += 1;
        c
    }

    fn back(&mut self) {
        self.at -= 1;
    }

    fn next_clean(&mut self) -> char {
        loop {
            let c = self.next();
            if c == END || c > ' ' {
                return c;
            }
        }
    }

    fn fail<T>(&self, message: &str) -> Result<T, JsonError> {
        Err(JsonError(format!("{message} at {}", self.at)))
    }

    fn object(&mut self) -> Result<Vec<(String, JsonValue)>, JsonError> {
        if self.next_clean() != '{' {
            return self.fail("A JSONObject text must begin with '{'");
        }
        let mut pairs: Vec<(String, JsonValue)> = Vec::new();
        loop {
            match self.next_clean() {
                END => return self.fail("A JSONObject text must end with '}'"),
                '}' => return Ok(pairs),
                _ => self.back(),
            }
            let key = match self.value()? {
                JsonValue::Text(text) => text,
                _ => return self.fail("Bad key"),
            };
            if self.next_clean() != ':' {
                return self.fail("Expected a ':' after a key");
            }
            if pairs.iter().any(|(k, _)| *k == key) {
                return self.fail("Duplicate key");
            }
            let value = self.value()?;
            pairs.push((key, value));
            match self.next_clean() {
                ';' | ',' => {
                    if self.next_clean() == '}' {
                        return Ok(pairs);
                    }
                    self.back();
                }
                '}' => return Ok(pairs),
                _ => return self.fail("Expected a ',' or '}'"),
            }
        }
    }

    fn value(&mut self) -> Result<JsonValue, JsonError> {
        match self.next_clean() {
            quote @ ('"' | '\'') => self.quoted(quote).map(JsonValue::Text),
            '{' => {
                self.back();
                self.object().map(|_| JsonValue::Object)
            }
            '[' => {
                self.back();
                self.list().map(|_| JsonValue::List)
            }
            _ => {
                self.back();
                self.unquoted()
            }
        }
    }

    fn list(&mut self) -> Result<(), JsonError> {
        if self.next_clean() != '[' {
            return self.fail("A JSONArray text must start with '['");
        }
        if self.next_clean() == ']' {
            return Ok(());
        }
        self.back();
        loop {
            if self.next_clean() == ',' {
                self.back();
            } else {
                self.back();
                self.value()?;
            }
            match self.next_clean() {
                ';' | ',' => {
                    if self.next_clean() == ']' {
                        return Ok(());
                    }
                    self.back();
                }
                ']' => return Ok(()),
                _ => return self.fail("Expected a ',' or ']'"),
            }
        }
    }

    fn quoted(&mut self, quote: char) -> Result<String, JsonError> {
        let mut out = String::new();
        loop {
            let c = self.next();
            match c {
                END | '\n' | '\r' => return self.fail("Unterminated string"),
                '\\' => out.push(self.escape()?),
                c if c == quote => return Ok(out),
                c => out.push(c),
            }
        }
    }

    fn escape(&mut self) -> Result<char, JsonError> {
        match self.next() {
            'b' => Ok('\u{8}'),
            't' => Ok('\t'),
            'n' => Ok('\n'),
            'f' => Ok('\u{c}'),
            'r' => Ok('\r'),
            'u' => self.unicode_escape(),
            c @ ('"' | '\'' | '\\' | '/') => Ok(c),
            _ => self.fail("Illegal escape"),
        }
    }

    fn unicode_escape(&mut self) -> Result<char, JsonError> {
        let mut code = 0u32;
        for _ in 0..4 {
            let Some(digit) = self.next().to_digit(16) else {
                return self.fail("Illegal escape");
            };
            code = code * 16 + digit;
        }
        // A lone surrogate has no scalar value; it reads as the replacement character.
        Ok(char::from_u32(code).unwrap_or('\u{fffd}'))
    }

    fn unquoted(&mut self) -> Result<JsonValue, JsonError> {
        let mut word = String::new();
        loop {
            let c = self.next();
            if c < ' ' || UNQUOTED_END.contains(c) {
                break;
            }
            word.push(c);
        }
        self.back();
        let word = word.trim();
        if word.is_empty() {
            return self.fail("Missing value");
        }
        Ok(word_value(word))
    }
}

fn word_value(word: &str) -> JsonValue {
    if word.eq_ignore_ascii_case("true") || word.eq_ignore_ascii_case("false") {
        return JsonValue::Boolean;
    }
    if word.eq_ignore_ascii_case("null") {
        return JsonValue::Null;
    }
    let starts_like_number = word.starts_with(|c: char| c.is_ascii_digit() || c == '-');
    if starts_like_number && word.parse::<f64>().is_ok() {
        return JsonValue::Number;
    }
    JsonValue::Text(word.to_owned())
}

/// The order a Java hash map of default size lists these keys (the order the game stores them in, which decides
/// what a file that fails half way has already stored): by bucket of the key's hash, then by insertion.
pub fn hash_map_order<T>(pairs: Vec<(String, T)>) -> Vec<(String, T)> {
    let mut capacity = INITIAL_BUCKETS;
    while pairs.len() > capacity * LOAD_FACTOR_NUMERATOR / LOAD_FACTOR_DENOMINATOR {
        capacity *= 2;
    }
    let mut keyed: Vec<(usize, usize, (String, T))> = pairs
        .into_iter()
        .enumerate()
        .map(|(position, pair)| (bucket_of(&pair.0, capacity), position, pair))
        .collect();
    keyed.sort_by_key(|(bucket, position, _)| (*bucket, *position));
    keyed.into_iter().map(|(_, _, pair)| pair).collect()
}

const INITIAL_BUCKETS: usize = 16;
const LOAD_FACTOR_NUMERATOR: usize = 3;
const LOAD_FACTOR_DENOMINATOR: usize = 4;

/// The Java text hash: 31 times the running hash plus each UTF-16 unit.
pub fn java_string_hash(text: &str) -> i32 {
    text.encode_utf16().fold(0i32, |hash, unit| {
        hash.wrapping_mul(31).wrapping_add(i32::from(unit))
    })
}

fn bucket_of(key: &str, capacity: usize) -> usize {
    let hash = java_string_hash(key) as u32;
    let spread = hash ^ (hash >> 16);
    spread as usize & (capacity - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(text: &str) -> Vec<String> {
        read_object(text)
            .unwrap()
            .into_iter()
            .map(|(k, _)| k)
            .collect()
    }

    #[test]
    fn lenient_forms_are_accepted() {
        assert_eq!(
            keys("{'a': 'x', b: \"y\"; c: \"z\",} trailing garbage"),
            ["a", "b", "c"]
        );
        let pairs = read_object("{\"e\": \"caf\\u00e9 \\/ \\\"q\\\"\"}").unwrap();
        assert_eq!(pairs[0].1, JsonValue::Text("café / \"q\"".to_owned()));
    }

    #[test]
    fn strict_forms_are_rejected() {
        for bad in [
            "",
            "  \n ",
            "\u{feff}{\"a\":\"b\"}",
            "[\"a\", \"b\"]",
            "{\"a\": \"cut",
            "{\"a\": \"line1\nline2\"}",
            "{\"a\" = \"b\"}",
            "{\"a\": \"b\", /* c */ \"d\": \"e\"}",
            "{\"a\": \"1\", \"a\": \"2\"}",
            "{\"a\": \"\\q\"}",
            "{",
            "{\"a\"",
        ] {
            assert!(read_object(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn values_that_are_not_text_are_reported() {
        let pairs = read_object("{\"n\": 5, \"b\": true, \"z\": null, \"l\": [\"a\"], \"o\": {\"a\": \"b\"}, \"big\": 12345678901234567890}").unwrap();
        let kinds: Vec<&JsonValue> = pairs.iter().map(|(_, v)| v).collect();
        assert_eq!(
            kinds,
            [
                &JsonValue::Number,
                &JsonValue::Boolean,
                &JsonValue::Null,
                &JsonValue::List,
                &JsonValue::Object,
                &JsonValue::Number
            ]
        );
    }

    #[test]
    fn hash_order_follows_buckets_then_insertion() {
        assert_eq!(java_string_hash("a"), 97);
        assert_eq!(java_string_hash("ab"), 3105);
        let ordered = hash_map_order(vec![("b".to_owned(), 1), ("a".to_owned(), 2)]);
        assert_eq!(ordered[0].0, "a");
    }
}

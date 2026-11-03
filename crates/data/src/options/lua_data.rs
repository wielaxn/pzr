//! A reader for the data-only Lua files of the option formats: the server's `SandboxVars` file and the shipped
//! presets. It understands assignments and `return` of table constructors, numbers, texts, booleans, `nil` and
//! the one call the presets use (`tonumber(Name.Key)`); anything else is a syntax error, as for a Lua chunk that
//! does not compile (spec sandbox-options F3).

use std::collections::HashMap;

/// A key of a table: a whole-number position or a text.
#[derive(Debug, Clone, PartialEq)]
pub enum LuaKey {
    Position(u64),
    Name(String),
}

/// A value of the data subset.
#[derive(Debug, Clone, PartialEq)]
pub enum LuaValue {
    Nil,
    Boolean(bool),
    Number(f64),
    Text(String),
    Table(LuaTable),
}

/// A table, in the order its entries were written.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LuaTable {
    pub entries: Vec<(LuaKey, LuaValue)>,
}

impl LuaTable {
    /// The value under a text key; the last entry wins when a key is written twice.
    pub fn get(&self, name: &str) -> Option<&LuaValue> {
        self.entries
            .iter()
            .rev()
            .find(|(key, _)| matches!(key, LuaKey::Name(n) if n == name))
            .map(|(_, value)| value)
    }
}

/// What running a chunk leaves behind: the globals it assigned and the value it returned.
#[derive(Debug, Clone, Default)]
pub struct LuaChunk {
    pub globals: HashMap<String, LuaValue>,
    pub returned: Option<LuaValue>,
}

/// Why a chunk does not compile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LuaSyntaxError(pub String);

/// Resolves the argument of `tonumber(Name.Key)` to a text, when it is known.
pub type NameResolver<'a> = &'a dyn Fn(&str) -> Option<String>;

/// Reads a chunk of the data subset.
pub fn read_chunk(text: &str, resolve: NameResolver<'_>) -> Result<LuaChunk, LuaSyntaxError> {
    let tokens = tokenize(text)?;
    let mut parser = Parser {
        tokens,
        position: 0,
        resolve,
    };
    parser.chunk()
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Name(String),
    Number(f64),
    Text(String),
    Symbol(char),
}

fn tokenize(text: &str) -> Result<Vec<Token>, LuaSyntaxError> {
    let chars: Vec<char> = text.chars().collect();
    let mut tokens = Vec::new();
    let mut at = 0;
    while at < chars.len() {
        let c = chars[at];
        if c.is_whitespace() {
            at += 1;
        } else if c == '-' && chars.get(at + 1) == Some(&'-') {
            at = skip_comment(&chars, at + 2);
        } else if c == '"' || c == '\'' {
            let (text, next) = read_quoted(&chars, at)?;
            tokens.push(Token::Text(text));
            at = next;
        } else if c == '[' && long_bracket_level(&chars, at).is_some() {
            let level = long_bracket_level(&chars, at).unwrap_or(0);
            let (text, next) = read_long(&chars, at, level)?;
            tokens.push(Token::Text(text));
            at = next;
        } else if c.is_ascii_digit() || (c == '.' && next_is_digit(&chars, at)) {
            let (number, next) = read_number(&chars, at)?;
            tokens.push(Token::Number(number));
            at = next;
        } else if c.is_alphabetic() || c == '_' {
            let start = at;
            while at < chars.len() && (chars[at].is_alphanumeric() || chars[at] == '_') {
                at += 1;
            }
            tokens.push(Token::Name(chars[start..at].iter().collect()));
        } else {
            tokens.push(Token::Symbol(c));
            at += 1;
        }
    }
    Ok(tokens)
}

fn next_is_digit(chars: &[char], at: usize) -> bool {
    chars.get(at + 1).is_some_and(char::is_ascii_digit)
}

/// The level of a long bracket opening at `at` (`[[` is 0, `[=[` is 1), when there is one.
fn long_bracket_level(chars: &[char], at: usize) -> Option<usize> {
    let mut level = 0;
    let mut i = at + 1;
    while chars.get(i) == Some(&'=') {
        level += 1;
        i += 1;
    }
    (chars.get(i) == Some(&'[')).then_some(level)
}

fn skip_comment(chars: &[char], at: usize) -> usize {
    if chars.get(at) == Some(&'[')
        && let Some(level) = long_bracket_level(chars, at)
        && let Ok((_, next)) = read_long(chars, at, level)
    {
        return next;
    }
    chars[at..]
        .iter()
        .position(|&c| c == '\n')
        .map_or(chars.len(), |offset| at + offset)
}

fn read_long(chars: &[char], at: usize, level: usize) -> Result<(String, usize), LuaSyntaxError> {
    let body_start = at + level + 2;
    let closing: Vec<char> = std::iter::once(']')
        .chain(std::iter::repeat_n('=', level))
        .chain(std::iter::once(']'))
        .collect();
    let mut i = body_start;
    while i + closing.len() <= chars.len() {
        if chars[i..i + closing.len()] == closing[..] {
            return Ok((chars[body_start..i].iter().collect(), i + closing.len()));
        }
        i += 1;
    }
    Err(LuaSyntaxError("unfinished long text".to_owned()))
}

fn read_quoted(chars: &[char], at: usize) -> Result<(String, usize), LuaSyntaxError> {
    let quote = chars[at];
    let mut out = String::new();
    let mut i = at + 1;
    while i < chars.len() {
        match chars[i] {
            c if c == quote => return Ok((out, i + 1)),
            '\n' => break,
            '\\' => {
                let (escaped, next) = read_escape(chars, i + 1)?;
                out.push_str(&escaped);
                i = next;
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    Err(LuaSyntaxError("unfinished text".to_owned()))
}

fn read_escape(chars: &[char], at: usize) -> Result<(String, usize), LuaSyntaxError> {
    let Some(&c) = chars.get(at) else {
        return Err(LuaSyntaxError("unfinished text".to_owned()));
    };
    if c.is_ascii_digit() {
        let mut code = 0u32;
        let mut i = at;
        while i < at + 3 && chars.get(i).is_some_and(char::is_ascii_digit) {
            code = code * 10 + chars[i].to_digit(10).unwrap_or(0);
            i += 1;
        }
        return Ok((char::from_u32(code).unwrap_or('?').to_string(), i));
    }
    let text = match c {
        'n' => "\n".to_owned(),
        't' => "\t".to_owned(),
        'r' => "\r".to_owned(),
        other => other.to_string(),
    };
    Ok((text, at + 1))
}

fn read_number(chars: &[char], at: usize) -> Result<(f64, usize), LuaSyntaxError> {
    let mut i = at;
    if chars[i] == '0' && matches!(chars.get(i + 1), Some('x' | 'X')) {
        i += 2;
        let start = i;
        while i < chars.len() && chars[i].is_ascii_hexdigit() {
            i += 1;
        }
        let digits: String = chars[start..i].iter().collect();
        let value = u64::from_str_radix(&digits, 16)
            .map_err(|_| LuaSyntaxError("malformed number".to_owned()))?;
        return Ok((value as f64, i));
    }
    while i < chars.len() {
        let c = chars[i];
        let exponent_sign = matches!(c, '+' | '-') && matches!(chars[i - 1], 'e' | 'E');
        if c.is_ascii_digit() || c == '.' || c == 'e' || c == 'E' || exponent_sign {
            i += 1;
        } else {
            break;
        }
    }
    let text: String = chars[at..i].iter().collect();
    let value = text
        .parse::<f64>()
        .map_err(|_| LuaSyntaxError(format!("malformed number {text}")))?;
    Ok((value, i))
}

struct Parser<'a> {
    tokens: Vec<Token>,
    position: usize,
    resolve: NameResolver<'a>,
}

impl Parser<'_> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.position)
    }

    fn peek_at(&self, ahead: usize) -> Option<&Token> {
        self.tokens.get(self.position + ahead)
    }

    fn next(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.position).cloned();
        self.position += 1;
        token
    }

    fn at_symbol(&self, symbol: char) -> bool {
        self.peek() == Some(&Token::Symbol(symbol))
    }

    fn expect_symbol(&mut self, symbol: char) -> Result<(), LuaSyntaxError> {
        if self.at_symbol(symbol) {
            self.position += 1;
            Ok(())
        } else {
            Err(LuaSyntaxError(format!("expected '{symbol}'")))
        }
    }

    fn chunk(&mut self) -> Result<LuaChunk, LuaSyntaxError> {
        let mut chunk = LuaChunk::default();
        while self.peek().is_some() {
            if self.at_symbol(';') {
                self.position += 1;
            } else if self.peek() == Some(&Token::Name("return".to_owned())) {
                self.position += 1;
                chunk.returned = Some(self.value()?);
                break;
            } else {
                self.assignment(&mut chunk)?;
            }
        }
        if self.position < self.tokens.len() {
            return Err(LuaSyntaxError("unexpected text after return".to_owned()));
        }
        Ok(chunk)
    }

    fn assignment(&mut self, chunk: &mut LuaChunk) -> Result<(), LuaSyntaxError> {
        if self.peek() == Some(&Token::Name("local".to_owned())) {
            self.position += 1;
        }
        let Some(Token::Name(name)) = self.next() else {
            return Err(LuaSyntaxError("expected a name".to_owned()));
        };
        let mut path = vec![name];
        while self.at_symbol('.') {
            self.position += 1;
            let Some(Token::Name(part)) = self.next() else {
                return Err(LuaSyntaxError("expected a name after '.'".to_owned()));
            };
            path.push(part);
        }
        self.expect_symbol('=')?;
        let value = self.value()?;
        assign_path(&mut chunk.globals, &path, value);
        Ok(())
    }

    fn value(&mut self) -> Result<LuaValue, LuaSyntaxError> {
        match self.next() {
            Some(Token::Number(n)) => Ok(LuaValue::Number(n)),
            Some(Token::Text(t)) => Ok(LuaValue::Text(t)),
            Some(Token::Symbol('-')) => match self.next() {
                Some(Token::Number(n)) => Ok(LuaValue::Number(-n)),
                _ => Err(LuaSyntaxError("expected a number after '-'".to_owned())),
            },
            Some(Token::Symbol('{')) => self.table_body(),
            Some(Token::Name(word)) => self.word_value(&word),
            _ => Err(LuaSyntaxError("expected a value".to_owned())),
        }
    }

    fn word_value(&mut self, word: &str) -> Result<LuaValue, LuaSyntaxError> {
        match word {
            "true" => Ok(LuaValue::Boolean(true)),
            "false" => Ok(LuaValue::Boolean(false)),
            "nil" => Ok(LuaValue::Nil),
            "tonumber" => self.tonumber_call(),
            _ => Err(LuaSyntaxError(format!("unsupported expression {word}"))),
        }
    }

    fn tonumber_call(&mut self) -> Result<LuaValue, LuaSyntaxError> {
        self.expect_symbol('(')?;
        let mut path = String::new();
        while let Some(token) = self.peek() {
            match token {
                Token::Name(part) => path.push_str(part),
                Token::Symbol('.') => path.push('.'),
                _ => break,
            }
            self.position += 1;
        }
        self.expect_symbol(')')?;
        let number = (self.resolve)(&path).and_then(|text| text.trim().parse::<f64>().ok());
        Ok(number.map_or(LuaValue::Nil, LuaValue::Number))
    }

    fn table_body(&mut self) -> Result<LuaValue, LuaSyntaxError> {
        let mut table = LuaTable::default();
        let mut next_position = 1;
        loop {
            if self.at_symbol('}') {
                self.position += 1;
                return Ok(LuaValue::Table(table));
            }
            let key = self.entry_key(&mut next_position)?;
            let value = self.value()?;
            table.entries.push((key, value));
            if self.at_symbol(',') || self.at_symbol(';') {
                self.position += 1;
            } else if !self.at_symbol('}') {
                return Err(LuaSyntaxError("expected ',' or '}'".to_owned()));
            }
        }
    }

    fn entry_key(&mut self, next_position: &mut u64) -> Result<LuaKey, LuaSyntaxError> {
        if let (Some(Token::Name(name)), Some(Token::Symbol('='))) = (self.peek(), self.peek_at(1))
        {
            let key = LuaKey::Name(name.clone());
            self.position += 2;
            return Ok(key);
        }
        if self.at_symbol('[') {
            self.position += 1;
            let key = match self.next() {
                Some(Token::Text(text)) => LuaKey::Name(text),
                Some(Token::Number(n)) if n >= 0.0 && n.fract() == 0.0 => {
                    LuaKey::Position(n as u64)
                }
                _ => return Err(LuaSyntaxError("unsupported table key".to_owned())),
            };
            self.expect_symbol(']')?;
            self.expect_symbol('=')?;
            return Ok(key);
        }
        let key = LuaKey::Position(*next_position);
        *next_position += 1;
        Ok(key)
    }
}

fn assign_path(globals: &mut HashMap<String, LuaValue>, path: &[String], value: LuaValue) {
    let Some((first, rest)) = path.split_first() else {
        return;
    };
    if rest.is_empty() {
        globals.insert(first.clone(), value);
        return;
    }
    let slot = globals
        .entry(first.clone())
        .or_insert_with(|| LuaValue::Table(LuaTable::default()));
    if let LuaValue::Table(table) = slot {
        set_in_table(table, rest, value);
    }
}

fn set_in_table(table: &mut LuaTable, path: &[String], value: LuaValue) {
    let Some((first, rest)) = path.split_first() else {
        return;
    };
    let key = LuaKey::Name(first.clone());
    let at = table.entries.iter().position(|(k, _)| *k == key);
    if rest.is_empty() {
        match at {
            Some(i) => table.entries[i].1 = value,
            None => table.entries.push((key, value)),
        }
        return;
    }
    if let Some(i) = at
        && let LuaValue::Table(inner) = &mut table.entries[i].1
    {
        set_in_table(inner, rest, value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Result<LuaChunk, LuaSyntaxError> {
        read_chunk(text, &|_| None)
    }

    #[test]
    fn reads_a_global_table_with_nested_tables_and_comments() {
        let chunk = read("-- note\nlocal x = 1\nSandboxVars = {\n  VERSION = 6, --[[c]] A = -2.5,\n  T = { B = 'x', C = true },\n}")
            .unwrap();
        let LuaValue::Table(vars) = &chunk.globals["SandboxVars"] else {
            panic!("table expected");
        };
        assert_eq!(vars.get("A"), Some(&LuaValue::Number(-2.5)));
        let Some(LuaValue::Table(t)) = vars.get("T") else {
            panic!("nested table expected");
        };
        assert_eq!(t.get("C"), Some(&LuaValue::Boolean(true)));
    }

    #[test]
    fn positional_and_bracket_keys_are_keys_not_names() {
        let chunk = read("return { 5, [\"k\"] = 1, [3] = 2 }").unwrap();
        let Some(LuaValue::Table(t)) = chunk.returned else {
            panic!("table expected");
        };
        assert_eq!(t.entries[0].0, LuaKey::Position(1));
        assert_eq!(t.entries[1].0, LuaKey::Name("k".to_owned()));
        assert_eq!(t.entries[2].0, LuaKey::Position(3));
    }

    #[test]
    fn tonumber_of_a_known_name_is_a_number() {
        let chunk = read_chunk("return { A = tonumber(Z.One) }", &|n| {
            (n == "Z.One").then(|| "1.6".to_owned())
        })
        .unwrap();
        let Some(LuaValue::Table(t)) = chunk.returned else {
            panic!("table expected");
        };
        assert_eq!(t.get("A"), Some(&LuaValue::Number(1.6)));
    }

    #[test]
    fn malformed_chunks_are_errors_not_panics() {
        for bad in [
            "SandboxVars = {\n Zombies = 3,\n this is not lua",
            "x = ",
            "x = {",
            "x = 'abc",
            "x = 1e",
            "return { [ ] = 1 }",
            "x = {} }",
            "= 3",
            "x = 0x",
            "\u{0}\u{1}",
        ] {
            assert!(read(bad).is_err(), "{bad:?} should not compile");
        }
    }
}

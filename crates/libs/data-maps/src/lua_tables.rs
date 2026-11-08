//! A reader for the data-only Lua files of a map folder (`objects.lua`, `regions.lua`, `roomtones.lua`,
//! `spawnpoints.lua`, `basements.lua`; spec map-extras.md Z1, Z11, S1, B4).
//!
//! The files are Lua source, so this module runs the small part of Lua they use: `local` variables, global and
//! field assignments, `function Name() ... end` with `return`, table constructors, numbers, texts, booleans,
//! `nil`, field reads and calls. What a call does is the host's business ([`LuaHost`]): the engine provides the
//! functions the shipped Lua provides, and a call the host does not know is an error naming it, so a file that
//! needs the Lua runtime is reported and not guessed. Any other Lua (loops, conditions, operators other than a
//! minus sign in front of a number) is a [`LuaError`], as for a chunk the reader cannot run. Never panics.

use std::collections::HashMap;
use std::fmt;

/// The deepest table or call nesting read; real files nest a few levels (keeps hostile input off the stack).
const MOST_NESTING_DEPTH: usize = 64;

/// A key of a table: a position (1 is the first) or a text.
#[derive(Debug, Clone, PartialEq)]
pub enum Key {
	Index(i64),
	Name(String),
}

/// A value of the data subset.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
	Nil,
	Boolean(bool),
	Number(f64),
	Text(String),
	Table(Table),
	/// A value only the host knows how to use (the object `Basements.getAPIv1()` returns).
	Handle(String),
}

/// A table, in the order its entries were written.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Table {
	pub entries: Vec<(Key, Value)>,
}

impl Table {
	/// The value under a text key; the last entry wins when a key is written twice.
	pub fn get(&self, name: &str) -> Option<&Value> {
		self.entries
			.iter()
			.rev()
			.find(|(key, _)| matches!(key, Key::Name(n) if n == name))
			.map(|(_, value)| value)
	}

	/// The positional items in order of position (entries with a number key, ascending).
	pub fn items(&self) -> Vec<&Value> {
		let mut items: Vec<(i64, &Value)> = self
			.entries
			.iter()
			.filter_map(|(key, value)| match key {
				Key::Index(i) => Some((*i, value)),
				Key::Name(_) => None,
			})
			.collect();
		items.sort_by_key(|(i, _)| *i);
		items.into_iter().map(|(_, value)| value).collect()
	}

	/// The entries with a text key, in the order written.
	pub fn named(&self) -> impl Iterator<Item = (&str, &Value)> {
		self.entries.iter().filter_map(|(key, value)| match key {
			Key::Name(name) => Some((name.as_str(), value)),
			Key::Index(_) => None,
		})
	}

	fn set(&mut self, key: Key, value: Value) {
		if let Some(entry) = self.entries.iter_mut().find(|(k, _)| *k == key) {
			entry.1 = value;
		} else {
			self.entries.push((key, value));
		}
	}
}

impl Value {
	/// The number, when this is one.
	pub fn as_number(&self) -> Option<f64> {
		match self {
			Value::Number(n) => Some(*n),
			_ => None,
		}
	}

	/// The text, when this is one.
	pub fn as_text(&self) -> Option<&str> {
		match self {
			Value::Text(t) => Some(t),
			_ => None,
		}
	}

	/// The table, when this is one.
	pub fn as_table(&self) -> Option<&Table> {
		match self {
			Value::Table(t) => Some(t),
			_ => None,
		}
	}
}

/// Why a chunk cannot be read or run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LuaError(pub String);

impl fmt::Display for LuaError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.write_str(&self.0)
	}
}

impl std::error::Error for LuaError {}

fn error<T>(message: impl Into<String>) -> Result<T, LuaError> {
	Err(LuaError(message.into()))
}

/// The functions and globals a file may use besides its own: the host supplies the engine's side of them.
pub trait LuaHost {
	/// Calls a function by its dotted name (`mergeTable`, `Basements.getAPIv1`) or a method by its name with the
	/// receiver value. `Err` is a call this host cannot run.
	fn call(
		&mut self,
		name: &str,
		receiver: Option<&Value>,
		args: Vec<Value>,
	) -> Result<Value, String>;
}

/// A host that knows no function: every call is an error.
pub struct NoHost;

impl LuaHost for NoHost {
	fn call(&mut self, name: &str, _: Option<&Value>, _: Vec<Value>) -> Result<Value, String> {
		Err(format!("function {name} needs the Lua runtime"))
	}
}

/// What running a chunk leaves behind: the globals it set and the functions it defined.
#[derive(Debug, Clone, Default)]
pub struct Chunk {
	pub globals: HashMap<String, Value>,
	functions: HashMap<String, Vec<Statement>>,
	/// The value of a top-level `return`.
	pub returned: Option<Value>,
}

impl Chunk {
	/// Whether the chunk defined a function of this name.
	pub fn defines(&self, name: &str) -> bool {
		self.functions.contains_key(name)
	}

	/// Runs a function the chunk defined (no arguments) and gives its returned value.
	pub fn call_function(&self, name: &str, host: &mut dyn LuaHost) -> Result<Value, LuaError> {
		let Some(body) = self.functions.get(name) else {
			return error(format!("function {name} is not defined"));
		};
		let mut scope = Scope::default();
		let mut globals = self.globals.clone();
		let flow = run_block(body, &mut scope, &mut globals, host)?;
		Ok(flow.unwrap_or(Value::Nil))
	}
}

/// Reads and runs a chunk: assignments take effect, functions are stored for [`Chunk::call_function`].
pub fn run_chunk(text: &str, host: &mut dyn LuaHost) -> Result<Chunk, LuaError> {
	let tokens = tokenize(text)?;
	let statements = Parser {
		tokens,
		at: 0,
		depth: 0,
	}
	.block(false)?;
	let mut chunk = Chunk::default();
	let mut scope = Scope::default();
	let mut globals: HashMap<String, Value> = HashMap::new();
	let mut functions = HashMap::new();
	for statement in &statements {
		if let Statement::Function(name, body) = statement {
			functions.insert(name.clone(), body.clone());
		}
	}
	let flow = run_block(&statements, &mut scope, &mut globals, host)?;
	chunk.globals = globals;
	chunk.functions = functions;
	chunk.returned = flow;
	Ok(chunk)
}

// ---------------------------------------------------------------------------------------------------------
// Tokens

#[derive(Debug, Clone, PartialEq)]
enum Token {
	Name(String),
	Number(f64),
	Text(String),
	Symbol(&'static str),
}

const SYMBOLS: [&str; 12] = ["{", "}", "(", ")", "[", "]", "=", ",", ";", ".", ":", "-"];

fn tokenize(text: &str) -> Result<Vec<Token>, LuaError> {
	let chars: Vec<char> = text.chars().collect();
	let mut tokens = Vec::new();
	let mut at = 0;
	while at < chars.len() {
		let c = chars[at];
		if c.is_whitespace() || c == '\u{feff}' {
			at += 1;
		} else if c == '-' && chars.get(at + 1) == Some(&'-') {
			at = skip_comment(&chars, at + 2);
		} else if c == '"' || c == '\'' {
			let (text, next) = read_quoted(&chars, at)?;
			tokens.push(Token::Text(text));
			at = next;
		} else if c == '[' && long_bracket_level(&chars, at).is_some() {
			let (text, next) = read_long_text(&chars, at)?;
			tokens.push(Token::Text(text));
			at = next;
		} else if c.is_ascii_digit() || (c == '.' && next_is_digit(&chars, at + 1)) {
			let (number, next) = read_number(&chars, at)?;
			tokens.push(Token::Number(number));
			at = next;
		} else if c.is_alphabetic() || c == '_' {
			let end = at
				+ chars[at..]
					.iter()
					.take_while(|c| c.is_alphanumeric() || **c == '_')
					.count();
			tokens.push(Token::Name(chars[at..end].iter().collect()));
			at = end;
		} else if let Some(symbol) = symbol_at(&chars, at) {
			tokens.push(Token::Symbol(symbol));
			at += symbol.len();
		} else {
			return error(format!("unexpected character {c:?}"));
		}
	}
	Ok(tokens)
}

fn next_is_digit(chars: &[char], at: usize) -> bool {
	chars.get(at).is_some_and(char::is_ascii_digit)
}

fn symbol_at(chars: &[char], at: usize) -> Option<&'static str> {
	SYMBOLS.iter().find(|s| s.starts_with(chars[at])).copied()
}

/// After `--`: a long comment `--[[ ... ]]` (any level) or the rest of the line.
fn skip_comment(chars: &[char], at: usize) -> usize {
	if chars.get(at) == Some(&'[')
		&& let Some(level) = long_bracket_level(chars, at)
	{
		return find_long_close(chars, at + level + 2, level).unwrap_or(chars.len());
	}
	chars[at..]
		.iter()
		.position(|c| *c == '\n')
		.map_or(chars.len(), |p| at + p + 1)
}

/// `[` followed by `=`s and `[`: the number of `=`.
fn long_bracket_level(chars: &[char], at: usize) -> Option<usize> {
	let level = chars[at + 1..].iter().take_while(|c| **c == '=').count();
	(chars.get(at + 1 + level) == Some(&'[')).then_some(level)
}

/// The index after the closing bracket of a long text of this level, searching from `from`.
fn find_long_close(chars: &[char], from: usize, level: usize) -> Option<usize> {
	let mut at = from;
	while at < chars.len() {
		if chars[at] == ']' {
			let equals = chars[at + 1..].iter().take_while(|c| **c == '=').count();
			if equals == level && chars.get(at + 1 + level) == Some(&']') {
				return Some(at + level + 2);
			}
		}
		at += 1;
	}
	None
}

fn read_long_text(chars: &[char], at: usize) -> Result<(String, usize), LuaError> {
	let level = long_bracket_level(chars, at).unwrap_or(0);
	let start = at + level + 2;
	let Some(end) = find_long_close(chars, start, level) else {
		return error("long text is not closed");
	};
	let mut text: String = chars[start..end - level - 2].iter().collect();
	if let Some(rest) = text
		.strip_prefix("\r\n")
		.or_else(|| text.strip_prefix('\n'))
	{
		text = rest.to_owned();
	}
	Ok((text, end))
}

fn read_quoted(chars: &[char], at: usize) -> Result<(String, usize), LuaError> {
	let quote = chars[at];
	let mut text = String::new();
	let mut i = at + 1;
	while i < chars.len() {
		let c = chars[i];
		if c == quote {
			return Ok((text, i + 1));
		}
		if c == '\n' {
			return error("text is not closed on its line");
		}
		if c == '\\' {
			let (decoded, next) = read_escape(chars, i + 1)?;
			text.push_str(&decoded);
			i = next;
		} else {
			text.push(c);
			i += 1;
		}
	}
	error("text is not closed")
}

fn read_escape(chars: &[char], at: usize) -> Result<(String, usize), LuaError> {
	let Some(&c) = chars.get(at) else {
		return error("text ends inside an escape");
	};
	let simple = match c {
		'n' => Some('\n'),
		't' => Some('\t'),
		'r' => Some('\r'),
		'a' => Some('\u{7}'),
		'b' => Some('\u{8}'),
		'f' => Some('\u{c}'),
		'v' => Some('\u{b}'),
		'\\' | '"' | '\'' | '\n' => Some(c),
		_ => None,
	};
	if let Some(s) = simple {
		return Ok((s.to_string(), at + 1));
	}
	if c.is_ascii_digit() {
		let digits: String = chars[at..]
			.iter()
			.take(3)
			.take_while(|c| c.is_ascii_digit())
			.collect();
		let code: u32 = digits.parse().unwrap_or(0);
		return match char::from_u32(code) {
			Some(ch) if code < 256 => Ok((ch.to_string(), at + digits.len())),
			_ => error("escape out of range"),
		};
	}
	error(format!("unknown escape \\{c}"))
}

fn read_number(chars: &[char], at: usize) -> Result<(f64, usize), LuaError> {
	if chars[at] == '0' && matches!(chars.get(at + 1), Some('x' | 'X')) {
		let digits: String = chars[at + 2..]
			.iter()
			.take_while(|c| c.is_ascii_hexdigit())
			.collect();
		return match u64::from_str_radix(&digits, 16) {
			Ok(n) => Ok((n as f64, at + 2 + digits.len())),
			Err(_) => error("bad hexadecimal number"),
		};
	}
	let mut end = at;
	let mut seen_exponent = false;
	while end < chars.len() {
		let c = chars[end];
		let sign_after_exponent = (c == '-' || c == '+') && matches!(chars[end - 1], 'e' | 'E');
		if c.is_ascii_digit() || c == '.' || sign_after_exponent {
			end += 1;
		} else if (c == 'e' || c == 'E') && !seen_exponent && end > at {
			seen_exponent = true;
			end += 1;
		} else {
			break;
		}
	}
	let text: String = chars[at..end].iter().collect();
	match text.parse::<f64>() {
		Ok(n) => Ok((n, end)),
		Err(_) => error(format!("bad number {text}")),
	}
}

// ---------------------------------------------------------------------------------------------------------
// Syntax tree

#[derive(Debug, Clone)]
enum Expr {
	Nil,
	Boolean(bool),
	Number(f64),
	Text(String),
	Table(Vec<TableItem>),
	Variable(String),
	Field(Box<Expr>, Box<Expr>),
	Call(Box<Expr>, Vec<Expr>),
	Method(Box<Expr>, String, Vec<Expr>),
	Negate(Box<Expr>),
}

#[derive(Debug, Clone)]
enum TableItem {
	Positional(Expr),
	Keyed(Expr, Expr),
}

#[derive(Debug, Clone)]
enum Statement {
	Local(String, Expr),
	Assign(Expr, Expr),
	Function(String, Vec<Statement>),
	Return(Option<Expr>),
	Call(Expr),
}

struct Parser {
	tokens: Vec<Token>,
	at: usize,
	depth: usize,
}

impl Parser {
	fn peek(&self) -> Option<&Token> {
		self.tokens.get(self.at)
	}

	fn peek_is(&self, symbol: &str) -> bool {
		matches!(self.peek(), Some(Token::Symbol(s)) if *s == symbol)
	}

	fn peek_name_is(&self, name: &str) -> bool {
		matches!(self.peek(), Some(Token::Name(n)) if n == name)
	}

	fn take_symbol(&mut self, symbol: &str) -> bool {
		let found = self.peek_is(symbol);
		if found {
			self.at += 1;
		}
		found
	}

	fn expect_symbol(&mut self, symbol: &str) -> Result<(), LuaError> {
		if self.take_symbol(symbol) {
			Ok(())
		} else {
			error(format!("expected {symbol:?} at token {}", self.at))
		}
	}

	fn expect_name(&mut self) -> Result<String, LuaError> {
		match self.peek() {
			Some(Token::Name(n)) => {
				let name = n.clone();
				self.at += 1;
				Ok(name)
			}
			_ => error(format!("expected a name at token {}", self.at)),
		}
	}

	/// Statements up to the end of the tokens, or up to `end` when `in_function`.
	fn block(&mut self, in_function: bool) -> Result<Vec<Statement>, LuaError> {
		let mut statements = Vec::new();
		loop {
			while self.take_symbol(";") {}
			if self.peek().is_none() {
				if in_function {
					return error("function is not closed");
				}
				return Ok(statements);
			}
			if in_function && self.peek_name_is("end") {
				self.at += 1;
				return Ok(statements);
			}
			let statement = self.statement()?;
			let is_return = matches!(statement, Statement::Return(_));
			statements.push(statement);
			if is_return {
				while self.take_symbol(";") {}
				if in_function && self.peek_name_is("end") {
					self.at += 1;
					return Ok(statements);
				}
				if !in_function && self.peek().is_none() {
					return Ok(statements);
				}
				return error("statements after return");
			}
		}
	}

	fn statement(&mut self) -> Result<Statement, LuaError> {
		if self.peek_name_is("local") {
			self.at += 1;
			let name = self.expect_name()?;
			let value = if self.take_symbol("=") {
				self.expr()?
			} else {
				Expr::Nil
			};
			return Ok(Statement::Local(name, value));
		}
		if self.peek_name_is("function") {
			self.at += 1;
			let name = self.expect_name()?;
			self.expect_symbol("(")?;
			self.expect_symbol(")")?;
			self.depth += 1;
			if self.depth > MOST_NESTING_DEPTH {
				return error("functions nest too deeply");
			}
			let body = self.block(true)?;
			self.depth -= 1;
			return Ok(Statement::Function(name, body));
		}
		if self.peek_name_is("return") {
			self.at += 1;
			let ends = self.peek().is_none() || self.peek_name_is("end") || self.peek_is(";");
			return Ok(Statement::Return(if ends {
				None
			} else {
				Some(self.expr()?)
			}));
		}
		let target = self.suffixed()?;
		if self.take_symbol("=") {
			let value = self.expr()?;
			return Ok(Statement::Assign(target, value));
		}
		match target {
			Expr::Call(..) | Expr::Method(..) => Ok(Statement::Call(target)),
			_ => error("expected an assignment or a call"),
		}
	}

	fn expr(&mut self) -> Result<Expr, LuaError> {
		self.depth += 1;
		if self.depth > MOST_NESTING_DEPTH {
			return error("values nest too deeply");
		}
		let result = self.expr_inner();
		self.depth -= 1;
		result
	}

	fn expr_inner(&mut self) -> Result<Expr, LuaError> {
		if self.take_symbol("-") {
			return Ok(Expr::Negate(Box::new(self.expr()?)));
		}
		match self.peek().cloned() {
			Some(Token::Number(n)) => {
				self.at += 1;
				Ok(Expr::Number(n))
			}
			Some(Token::Text(t)) => {
				self.at += 1;
				Ok(Expr::Text(t))
			}
			Some(Token::Name(n)) if n == "nil" => {
				self.at += 1;
				Ok(Expr::Nil)
			}
			Some(Token::Name(n)) if n == "true" || n == "false" => {
				self.at += 1;
				Ok(Expr::Boolean(n == "true"))
			}
			Some(Token::Symbol("{")) => self.table(),
			_ => self.suffixed(),
		}
	}

	fn table(&mut self) -> Result<Expr, LuaError> {
		self.expect_symbol("{")?;
		let mut items = Vec::new();
		while !self.peek_is("}") {
			if self.peek().is_none() {
				return error("table is not closed");
			}
			items.push(self.table_item()?);
			if !self.take_symbol(",") && !self.take_symbol(";") && !self.peek_is("}") {
				return error(format!("expected ',' or '}}' at token {}", self.at));
			}
		}
		self.expect_symbol("}")?;
		Ok(Expr::Table(items))
	}

	fn table_item(&mut self) -> Result<TableItem, LuaError> {
		if self.peek_is("[") {
			self.at += 1;
			let key = self.expr()?;
			self.expect_symbol("]")?;
			self.expect_symbol("=")?;
			return Ok(TableItem::Keyed(key, self.expr()?));
		}
		let named = matches!(self.peek(), Some(Token::Name(_)))
			&& matches!(self.tokens.get(self.at + 1), Some(Token::Symbol("=")));
		if named {
			let name = self.expect_name()?;
			self.at += 1;
			return Ok(TableItem::Keyed(Expr::Text(name), self.expr()?));
		}
		Ok(TableItem::Positional(self.expr()?))
	}

	/// A variable or parenthesised expression with field reads, calls and method calls after it.
	fn suffixed(&mut self) -> Result<Expr, LuaError> {
		let mut expr = if self.take_symbol("(") {
			let inner = self.expr()?;
			self.expect_symbol(")")?;
			inner
		} else {
			Expr::Variable(self.expect_name()?)
		};
		loop {
			if self.take_symbol(".") {
				let name = self.expect_name()?;
				expr = Expr::Field(Box::new(expr), Box::new(Expr::Text(name)));
			} else if self.peek_is("[") {
				self.at += 1;
				let key = self.expr()?;
				self.expect_symbol("]")?;
				expr = Expr::Field(Box::new(expr), Box::new(key));
			} else if self.take_symbol(":") {
				let name = self.expect_name()?;
				let args = self.arguments()?;
				expr = Expr::Method(Box::new(expr), name, args);
			} else if self.peek_is("(")
				|| self.peek_is("{")
				|| matches!(self.peek(), Some(Token::Text(_)))
			{
				let args = self.arguments()?;
				expr = Expr::Call(Box::new(expr), args);
			} else {
				return Ok(expr);
			}
		}
	}

	fn arguments(&mut self) -> Result<Vec<Expr>, LuaError> {
		if self.peek_is("{") {
			return Ok(vec![self.table()?]);
		}
		if let Some(Token::Text(t)) = self.peek().cloned() {
			self.at += 1;
			return Ok(vec![Expr::Text(t)]);
		}
		self.expect_symbol("(")?;
		let mut args = Vec::new();
		while !self.peek_is(")") {
			args.push(self.expr()?);
			if !self.take_symbol(",") && !self.peek_is(")") {
				return error("expected ',' or ')' in the arguments");
			}
		}
		self.expect_symbol(")")?;
		Ok(args)
	}
}

// ---------------------------------------------------------------------------------------------------------
// Running

#[derive(Default)]
struct Scope {
	locals: HashMap<String, Value>,
}

type Globals = HashMap<String, Value>;

fn run_block(
	statements: &[Statement],
	scope: &mut Scope,
	globals: &mut Globals,
	host: &mut dyn LuaHost,
) -> Result<Option<Value>, LuaError> {
	for statement in statements {
		match statement {
			Statement::Local(name, expr) => {
				let value = eval(expr, scope, globals, host)?;
				scope.locals.insert(name.clone(), value);
			}
			Statement::Assign(target, expr) => {
				let value = eval(expr, scope, globals, host)?;
				assign(target, value, scope, globals, host)?;
			}
			Statement::Function(..) => {}
			Statement::Return(expr) => {
				return match expr {
					Some(e) => Ok(Some(eval(e, scope, globals, host)?)),
					None => Ok(Some(Value::Nil)),
				};
			}
			Statement::Call(expr) => {
				eval(expr, scope, globals, host)?;
			}
		}
	}
	Ok(None)
}

fn eval(
	expr: &Expr,
	scope: &mut Scope,
	globals: &mut Globals,
	host: &mut dyn LuaHost,
) -> Result<Value, LuaError> {
	match expr {
		Expr::Nil => Ok(Value::Nil),
		Expr::Boolean(b) => Ok(Value::Boolean(*b)),
		Expr::Number(n) => Ok(Value::Number(*n)),
		Expr::Text(t) => Ok(Value::Text(t.clone())),
		Expr::Negate(inner) => match eval(inner, scope, globals, host)? {
			Value::Number(n) => Ok(Value::Number(-n)),
			_ => error("a minus sign needs a number"),
		},
		Expr::Variable(name) => Ok(lookup(name, scope, globals)),
		Expr::Table(items) => eval_table(items, scope, globals, host),
		Expr::Field(object, key) => {
			let object = eval(object, scope, globals, host)?;
			let key = eval(key, scope, globals, host)?;
			match (&object, key_of(&key)) {
				(Value::Table(table), Some(key)) => Ok(table
					.entries
					.iter()
					.rev()
					.find(|(k, _)| *k == key)
					.map_or(Value::Nil, |(_, v)| v.clone())),
				_ => error("a field is read from something that is not a table"),
			}
		}
		Expr::Call(callee, args) => {
			let name = dotted_name(callee).ok_or_else(|| {
				LuaError("a call of something that is not a function name".into())
			})?;
			let values = eval_all(args, scope, globals, host)?;
			host.call(&name, None, values).map_err(LuaError)
		}
		Expr::Method(receiver, name, args) => {
			let receiver = eval(receiver, scope, globals, host)?;
			let values = eval_all(args, scope, globals, host)?;
			host.call(name, Some(&receiver), values).map_err(LuaError)
		}
	}
}

fn eval_all(
	args: &[Expr],
	scope: &mut Scope,
	globals: &mut Globals,
	host: &mut dyn LuaHost,
) -> Result<Vec<Value>, LuaError> {
	args.iter().map(|a| eval(a, scope, globals, host)).collect()
}

fn lookup(name: &str, scope: &Scope, globals: &Globals) -> Value {
	scope
		.locals
		.get(name)
		.or_else(|| globals.get(name))
		.cloned()
		.unwrap_or(Value::Nil)
}

fn dotted_name(expr: &Expr) -> Option<String> {
	match expr {
		Expr::Variable(name) => Some(name.clone()),
		Expr::Field(object, key) => match key.as_ref() {
			Expr::Text(field) => Some(format!("{}.{field}", dotted_name(object)?)),
			_ => None,
		},
		_ => None,
	}
}

fn key_of(value: &Value) -> Option<Key> {
	match value {
		Value::Text(t) => Some(Key::Name(t.clone())),
		Value::Number(n) if n.fract() == 0.0 && n.abs() < 9.0e15 => Some(Key::Index(*n as i64)),
		_ => None,
	}
}

fn eval_table(
	items: &[TableItem],
	scope: &mut Scope,
	globals: &mut Globals,
	host: &mut dyn LuaHost,
) -> Result<Value, LuaError> {
	let mut table = Table::default();
	let mut next_position = 1;
	for item in items {
		match item {
			TableItem::Positional(expr) => {
				let value = eval(expr, scope, globals, host)?;
				table.set(Key::Index(next_position), value);
				next_position += 1;
			}
			TableItem::Keyed(key, expr) => {
				let key = eval(key, scope, globals, host)?;
				let value = eval(expr, scope, globals, host)?;
				let Some(key) = key_of(&key) else {
					return error("a table key must be a text or a whole number");
				};
				table.set(key, value);
			}
		}
	}
	Ok(Value::Table(table))
}

fn assign(
	target: &Expr,
	value: Value,
	scope: &mut Scope,
	globals: &mut Globals,
	host: &mut dyn LuaHost,
) -> Result<(), LuaError> {
	match target {
		Expr::Variable(name) => {
			if scope.locals.contains_key(name) {
				scope.locals.insert(name.clone(), value);
			} else {
				globals.insert(name.clone(), value);
			}
			Ok(())
		}
		Expr::Field(object, key) => {
			let key = eval(key, scope, globals, host)?;
			let Some(key) = key_of(&key) else {
				return error("a table key must be a text or a whole number");
			};
			let mut container = eval(object, scope, globals, host)?;
			let Value::Table(table) = &mut container else {
				return error("a field is set on something that is not a table");
			};
			table.set(key, value);
			// Tables are values here: write the changed table back to its variable.
			assign(object, container, scope, globals, host)
		}
		_ => error("cannot assign to this"),
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn run(text: &str) -> Result<Chunk, LuaError> {
		run_chunk(text, &mut NoHost)
	}

	#[test]
	fn a_global_assigned_a_list_of_tables_is_read() {
		let chunk =
			run("objects = {\n  { name = \"A\", x = 5, y = -3, ok = true },\n  { 1, 2 }, -- c\n}")
				.unwrap();
		let list = chunk.globals["objects"].as_table().unwrap().items();
		assert_eq!(list.len(), 2);
		let first = list[0].as_table().unwrap();
		assert_eq!(first.get("name"), Some(&Value::Text("A".into())));
		assert_eq!(first.get("y"), Some(&Value::Number(-3.0)));
		assert_eq!(first.get("ok"), Some(&Value::Boolean(true)));
	}

	#[test]
	fn a_function_with_local_lists_returns_a_table_keyed_by_name() {
		let text = "function F()\n local a = { {posX = 1} }\n return { x = a, y = a }\nend";
		let chunk = run(text).unwrap();
		assert!(chunk.defines("F"));
		let result = chunk.call_function("F", &mut NoHost).unwrap();
		let table = result.as_table().unwrap();
		assert_eq!(table.get("x"), table.get("y"));
		assert_eq!(table.get("x").unwrap().as_table().unwrap().items().len(), 1);
	}

	#[test]
	fn an_unknown_call_is_an_error_naming_it() {
		let chunk = run("function F() return { a = mergeTable({}, {}) } end").unwrap();
		let error = chunk.call_function("F", &mut NoHost).unwrap_err();
		assert!(error.0.contains("mergeTable"));
	}

	#[test]
	fn a_host_runs_calls_and_method_calls() {
		struct Host(Vec<String>);
		impl LuaHost for Host {
			fn call(
				&mut self,
				name: &str,
				receiver: Option<&Value>,
				args: Vec<Value>,
			) -> Result<Value, String> {
				self.0
					.push(format!("{name}/{}/{}", receiver.is_some(), args.len()));
				Ok(Value::Handle("api".into()))
			}
		}
		let mut host = Host(Vec::new());
		run_chunk(
			"local api = Basements.getAPIv1()\napi:add('m', {})",
			&mut host,
		)
		.unwrap();
		assert_eq!(host.0, ["Basements.getAPIv1/false/0", "add/true/2"]);
	}

	#[test]
	fn comments_and_long_texts_and_escapes_are_read() {
		let chunk = run("--[[ a\nb ]] t = \"a\\n\\65\" u = [[x]] -- end").unwrap();
		assert_eq!(chunk.globals["t"].as_text(), Some("a\nA"));
		assert_eq!(chunk.globals["u"].as_text(), Some("x"));
	}

	#[test]
	fn field_assignments_change_the_table() {
		let chunk = run("w = {}\nw[\"k\"] = 3\nw.j = 4").unwrap();
		let table = chunk.globals["w"].as_table().unwrap();
		assert_eq!(table.get("k"), Some(&Value::Number(3.0)));
		assert_eq!(table.get("j"), Some(&Value::Number(4.0)));
	}

	#[test]
	fn malformed_input_is_an_error_and_never_a_panic() {
		for text in [
			"x = {",
			"x = ",
			"function F(",
			"x = \"abc",
			"x = 1 2",
			"return return",
			"x = {1 2}",
			"[[",
			"--[[ never",
			"x = 0xZ",
			"f(",
			"a.b.c",
			"x = -\"a\"",
			"\u{0}",
			"x = {[1]}",
			"function F() return 1",
			"x = 1e",
			":",
			"x = '\\",
			"x = ((((",
			"local",
		] {
			let _ = run(text);
		}
		let deep = format!("x = {}{}", "{".repeat(500), "}".repeat(500));
		assert!(run(&deep).is_err());
	}

	#[test]
	fn statements_after_a_return_are_refused() {
		assert!(run("function F() return 1 x = 2 end").is_err());
	}
}

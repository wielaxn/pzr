//! The sandbox and server options Lua reads and writes (`getSandboxOptions():getOptionByName(name):setValue(v)`,
//! spec oracle-capabilities O10), and their way into the typed [`SimOptions`] the rules read.
//!
//! The list of options (name, type, default) is game interface data: the host is given it as an [`OptionBook`], which
//! reads the two tables of `spec/data/sandbox-options.tsv` and `spec/data/server-options.tsv` (or any text in that
//! shape). Every change a script makes rebuilds the world's [`SimOptions`] from the current values, so a rule always
//! reads what the option objects say.

use std::collections::HashMap;

use pz_actors::OptionSource;

/// The value of one option.
#[derive(Clone, Debug, PartialEq)]
pub enum OptionValue {
	Flag(bool),
	Number(f64),
	Text(String),
}

/// What kind of option it is; the kind decides the class of the Lua object and how a written number is cut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionKind {
	Boolean,
	/// A choice among numbered values.
	Choice,
	/// A whole number.
	Whole,
	Decimal,
	/// A line of text.
	Text,
	/// Several lines of text (the server's `text` options).
	Paragraph,
}

/// One option of the book.
#[derive(Clone, Debug)]
pub struct OptionSpec {
	pub name: String,
	/// The named table of `SandboxVars` the option lives in (`Map`, `ZombieLore`); empty for a top-level option.
	pub table: String,
	pub kind: OptionKind,
	pub default: OptionValue,
	/// How many values a choice has (the `values` column; 0 for the other kinds).
	pub choice_count: u32,
	/// The smallest and largest value of a number option (the `min` and `max` columns).
	pub range: Option<(f64, f64)>,
	/// The translation key of the option's name (the `name_key` column; the sandbox table only).
	pub name_key: String,
	/// The start of the translation keys of a choice's values (the `value_key` column): value `i` is `<value_key><i>`.
	pub value_key: String,
	/// The page of the option screens that lists it (the `page` column).
	pub page: String,
}

/// The options of both sets, with their defaults.
#[derive(Clone, Debug, Default)]
pub struct OptionBook {
	pub sandbox: Vec<OptionSpec>,
	pub server: Vec<OptionSpec>,
}

/// The column that holds the option's type in each table.
const TYPE_COLUMN: &str = "type";
const NAME_COLUMN: &str = "name";
const TABLE_COLUMN: &str = "table";
const DEFAULT_COLUMN: &str = "default";
const VALUES_COLUMN: &str = "values";
const MIN_COLUMN: &str = "min";
const MAX_COLUMN: &str = "max";
const NAME_KEY_COLUMN: &str = "name_key";
const VALUE_KEY_COLUMN: &str = "value_key";
const PAGE_COLUMN: &str = "page";

impl OptionBook {
	/// The book from the text of the two tables (tab separated, first line the column names).
	pub fn from_tables(
		sandbox: &str,
		server: &str,
	) -> Result<OptionBook, String> {
		Ok(OptionBook {
			sandbox: read_table(sandbox)?,
			server: read_table(server)?,
		})
	}
}

fn read_table(text: &str) -> Result<Vec<OptionSpec>, String> {
	let mut lines = text.lines();
	let header: Vec<&str> =
		lines.next().ok_or("an option table without a header")?.split('\t').collect();
	let column = |name: &str| {
		header
			.iter()
			.position(|h| *h == name)
			.ok_or_else(|| format!("the option table has no `{name}` column"))
	};
	let (name_at, type_at, default_at) =
		(column(NAME_COLUMN)?, column(TYPE_COLUMN)?, column(DEFAULT_COLUMN)?);
	let values_at = column(VALUES_COLUMN)?;
	let table_at = header.iter().position(|h| *h == TABLE_COLUMN);
	let optional = |name: &str| header.iter().position(|h| *h == name);
	let extra = ExtraColumns {
		min: optional(MIN_COLUMN),
		max: optional(MAX_COLUMN),
		name_key: optional(NAME_KEY_COLUMN),
		value_key: optional(VALUE_KEY_COLUMN),
		page: optional(PAGE_COLUMN),
	};
	lines
		.filter(|line| !line.trim().is_empty())
		.map(|line| {
			let cells: Vec<&str> = line.split('\t').collect();
			let cell = |at: usize| cells.get(at).copied().unwrap_or_default();
			let table = table_at.map_or("", cell);
			let mut spec =
				spec_of(cell(name_at), table, cell(type_at), cell(default_at), cell(values_at))?;
			let text_of = |at: Option<usize>| at.map_or("", cell).to_owned();
			spec.range = number_range(text_of(extra.min).as_str(), text_of(extra.max).as_str());
			spec.name_key = text_of(extra.name_key);
			spec.value_key = text_of(extra.value_key);
			spec.page = text_of(extra.page);
			Ok(spec)
		})
		.collect()
}

/// The positions of the columns an option table may lack.
struct ExtraColumns {
	min: Option<usize>,
	max: Option<usize>,
	name_key: Option<usize>,
	value_key: Option<usize>,
	page: Option<usize>,
}

/// The range two cells give, when both are numbers.
fn number_range(
	min: &str,
	max: &str,
) -> Option<(f64, f64)> {
	Some((min.parse().ok()?, max.parse().ok()?))
}

fn spec_of(
	name: &str,
	table: &str,
	type_name: &str,
	default: &str,
	values: &str,
) -> Result<OptionSpec, String> {
	let kind = match type_name {
		"boolean" => OptionKind::Boolean,
		"enum" => OptionKind::Choice,
		"integer" => OptionKind::Whole,
		"double" => OptionKind::Decimal,
		"string" => OptionKind::Text,
		"text" => OptionKind::Paragraph,
		other => return Err(format!("option {name} has the unknown type {other}")),
	};
	let default = match kind {
		OptionKind::Boolean => OptionValue::Flag(default == "true"),
		OptionKind::Text | OptionKind::Paragraph => OptionValue::Text(default.to_owned()),
		_ => OptionValue::Number(default.parse().unwrap_or(0.0)),
	};
	Ok(OptionSpec {
		name: name.to_owned(),
		table: table.to_owned(),
		kind,
		default,
		choice_count: values.parse().unwrap_or(0),
		range: None,
		name_key: String::new(),
		value_key: String::new(),
		page: String::new(),
	})
}

/// The options of one set with their current values.
#[derive(Clone)]
pub struct OptionSet {
	specs: Vec<OptionSpec>,
	values: Vec<OptionValue>,
	by_name: HashMap<String, usize>,
}

impl OptionSet {
	fn new(specs: Vec<OptionSpec>) -> OptionSet {
		let values = specs.iter().map(|s| s.default.clone()).collect();
		let by_name = specs.iter().enumerate().map(|(at, s)| (s.name.clone(), at)).collect();
		OptionSet {
			specs,
			values,
			by_name,
		}
	}

	/// How many options the set has.
	pub fn len(&self) -> usize {
		self.specs.len()
	}

	/// Whether the set has no option.
	pub fn is_empty(&self) -> bool {
		self.specs.is_empty()
	}

	/// The position of the option with this name.
	pub fn find(
		&self,
		name: &str,
	) -> Option<usize> {
		self.by_name.get(name).copied()
	}

	pub fn spec(
		&self,
		at: usize,
	) -> &OptionSpec {
		&self.specs[at]
	}

	pub fn value(
		&self,
		at: usize,
	) -> &OptionValue {
		&self.values[at]
	}

	pub fn set_value(
		&mut self,
		at: usize,
		value: OptionValue,
	) {
		self.values[at] = value;
	}

	fn number(
		&self,
		name: &str,
	) -> Option<f64> {
		match self.values[self.find(name)?] {
			OptionValue::Number(n) => Some(n),
			_ => None,
		}
	}

	fn flag(
		&self,
		name: &str,
	) -> Option<bool> {
		match self.values[self.find(name)?] {
			OptionValue::Flag(flag) => Some(flag),
			_ => None,
		}
	}
}

/// Both option sets of a host.
pub struct OptionStore {
	pub sandbox: OptionSet,
	pub server: OptionSet,
	/// The separate sandbox option objects the Lua made with `SandboxOptions.new()`: each starts as a copy of the process's own and changes alone.
	pub copies: Vec<OptionSet>,
}

impl OptionStore {
	pub fn new(book: OptionBook) -> OptionStore {
		OptionStore {
			sandbox: OptionSet::new(book.sandbox),
			server: OptionSet::new(book.server),
			copies: Vec::new(),
		}
	}

	/// A new separate sandbox option object, a copy of the process's own, and its number.
	pub fn new_copy(&mut self) -> u32 {
		self.copies.push(self.sandbox.clone());
		(self.copies.len() - 1) as u32
	}
}

impl pz_climate::StartOptions for OptionStore {
	fn sandbox_whole(
		&self,
		name: &str,
	) -> Option<i64> {
		OptionSource::sandbox_whole(self, name)
	}
}

impl OptionSource for OptionStore {
	fn sandbox_whole(
		&self,
		name: &str,
	) -> Option<i64> {
		let at = self.sandbox.find(name)?;
		match self.sandbox.spec(at).kind {
			OptionKind::Choice | OptionKind::Whole => self.sandbox.number(name).map(|n| n as i64),
			_ => None,
		}
	}

	fn sandbox_decimal(
		&self,
		name: &str,
	) -> Option<f64> {
		self.sandbox.number(name)
	}

	fn sandbox_flag(
		&self,
		name: &str,
	) -> Option<bool> {
		self.sandbox.flag(name)
	}

	fn server_flag(
		&self,
		name: &str,
	) -> Option<bool> {
		self.server.flag(name)
	}

	fn day_length_minutes(&self) -> Option<f64> {
		// The day length is the game clock's own setting (`GameTime.setMinutesPerDay`), not derived from the option here.
		None
	}
}

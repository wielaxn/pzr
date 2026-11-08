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
	Text,
}

/// One option of the book.
#[derive(Clone, Debug)]
pub struct OptionSpec {
	pub name: String,
	pub kind: OptionKind,
	pub default: OptionValue,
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
const DEFAULT_COLUMN: &str = "default";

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
	lines
		.filter(|line| !line.trim().is_empty())
		.map(|line| {
			let cells: Vec<&str> = line.split('\t').collect();
			let cell = |at: usize| cells.get(at).copied().unwrap_or_default();
			spec_of(cell(name_at), cell(type_at), cell(default_at))
		})
		.collect()
}

fn spec_of(
	name: &str,
	type_name: &str,
	default: &str,
) -> Result<OptionSpec, String> {
	let kind = match type_name {
		"boolean" => OptionKind::Boolean,
		"enum" => OptionKind::Choice,
		"integer" => OptionKind::Whole,
		"double" => OptionKind::Decimal,
		"string" | "text" => OptionKind::Text,
		other => return Err(format!("option {name} has the unknown type {other}")),
	};
	let default = match kind {
		OptionKind::Boolean => OptionValue::Flag(default == "true"),
		OptionKind::Text => OptionValue::Text(default.to_owned()),
		_ => OptionValue::Number(default.parse().unwrap_or(0.0)),
	};
	Ok(OptionSpec {
		name: name.to_owned(),
		kind,
		default,
	})
}

/// The options of one set with their current values.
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
}

impl OptionStore {
	pub fn new(book: OptionBook) -> OptionStore {
		OptionStore {
			sandbox: OptionSet::new(book.sandbox),
			server: OptionSet::new(book.server),
		}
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

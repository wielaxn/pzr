//! Typed reads of one TOML table that remember which keys were read, so the keys nobody read can be reported as unknown (spec PM2.8).

use crate::refusal::{Refusal, RefusalKind, Warning};

/// A table being read. `path` names it in messages (`""` for the top of the file, `lua` for `[lua]`).
pub(super) struct Fields<'a> {
	path: &'a str,
	table: &'a toml::Table,
	used: Vec<&'a str>,
}

impl<'a> Fields<'a> {
	pub fn new(path: &'a str, table: &'a toml::Table) -> Fields<'a> {
		Fields {
			path,
			table,
			used: Vec::new(),
		}
	}

	pub fn key_path(&self, key: &str) -> String {
		if self.path.is_empty() {
			key.to_owned()
		} else {
			format!("{}.{key}", self.path)
		}
	}

	fn take(&mut self, key: &'a str) -> Option<&'a toml::Value> {
		self.used.push(key);
		self.table.get(key)
	}

	fn wrong_type(&self, key: &str, wanted: &str) -> Refusal {
		Refusal::new(
			RefusalKind::WrongType,
			format!("`{}` must be {wanted}", self.key_path(key)),
		)
	}

	pub fn text(&mut self, key: &'a str) -> Result<Option<&'a str>, Refusal> {
		match self.take(key) {
			None => Ok(None),
			Some(toml::Value::String(text)) => Ok(Some(text)),
			Some(_) => Err(self.wrong_type(key, "text")),
		}
	}

	pub fn require_text(&mut self, key: &'a str) -> Result<&'a str, Refusal> {
		self.text(key)?.ok_or_else(|| {
			Refusal::new(
				RefusalKind::MissingKey,
				format!("the manifest has no `{}`", self.key_path(key)),
			)
		})
	}

	pub fn integer(&mut self, key: &'a str) -> Result<Option<i64>, Refusal> {
		match self.take(key) {
			None => Ok(None),
			Some(toml::Value::Integer(number)) => Ok(Some(*number)),
			Some(_) => Err(self.wrong_type(key, "a whole number")),
		}
	}

	pub fn boolean(&mut self, key: &'a str) -> Result<Option<bool>, Refusal> {
		match self.take(key) {
			None => Ok(None),
			Some(toml::Value::Boolean(flag)) => Ok(Some(*flag)),
			Some(_) => Err(self.wrong_type(key, "true or false")),
		}
	}

	pub fn text_list(&mut self, key: &'a str) -> Result<Option<Vec<&'a str>>, Refusal> {
		let Some(value) = self.take(key) else {
			return Ok(None);
		};
		let Some(items) = value.as_array() else {
			return Err(self.wrong_type(key, "a list of text"));
		};
		items
			.iter()
			.map(|item| {
				item.as_str()
					.ok_or_else(|| self.wrong_type(key, "a list of text"))
			})
			.collect::<Result<Vec<_>, _>>()
			.map(Some)
	}

	pub fn table(&mut self, key: &'a str) -> Result<Option<&'a toml::Table>, Refusal> {
		match self.take(key) {
			None => Ok(None),
			Some(toml::Value::Table(table)) => Ok(Some(table)),
			Some(_) => Err(self.wrong_type(key, "a table")),
		}
	}

	/// The value as it is, for a key whose type the caller decides.
	pub fn value(&mut self, key: &'a str) -> Option<&'a toml::Value> {
		self.take(key)
	}

	/// Adds a warning for every key of the table that no read asked for.
	pub fn finish(self, warnings: &mut Vec<Warning>) {
		for key in self.table.keys() {
			if !self.used.contains(&key.as_str()) {
				warnings.push(Warning::UnknownKey {
					path: self.key_path(key),
				});
			}
		}
	}
}

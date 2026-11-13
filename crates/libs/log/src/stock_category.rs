//! A category of the stock's list (spec LG1): its name, its start-up level and the native category it maps to.

use crate::const_str::same;
use crate::role::Role;
use crate::stock_level::StockLevel;
use crate::stock_table::{STOCK_TABLE, StockRow};

/// One of the stock's 76 categories, as an index into the table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct StockCategory(u8);

/// How many stock categories there are.
pub const STOCK_CATEGORY_COUNT: usize = STOCK_TABLE.len();

impl StockCategory {
	/// The category with the stock's spelling, if there is one (case sensitive, as `-debuglog` reads it).
	pub const fn by_name(name: &str) -> Option<StockCategory> {
		let mut i = 0;
		while i < STOCK_TABLE.len() {
			if same(STOCK_TABLE[i].name, name) {
				return Some(StockCategory(i as u8));
			}
			i += 1;
		}
		None
	}

	/// The category whose lines the native category `native` also writes to, if the stock logs the same thing.
	pub const fn by_native_name(native: &str) -> Option<StockCategory> {
		let mut i = 0;
		while i < STOCK_TABLE.len() {
			if same(STOCK_TABLE[i].native, native) {
				return Some(StockCategory(i as u8));
			}
			i += 1;
		}
		None
	}

	/// The category at `index` of the table.
	pub const fn from_index(index: usize) -> StockCategory {
		assert!(index < STOCK_TABLE.len());
		StockCategory(index as u8)
	}

	/// Every stock category, in table order.
	pub fn all() -> impl Iterator<Item = StockCategory> {
		(0..STOCK_CATEGORY_COUNT).map(StockCategory::from_index)
	}

	/// Position in the table.
	pub const fn index(self) -> usize {
		self.0 as usize
	}

	const fn row(self) -> &'static StockRow {
		&STOCK_TABLE[self.0 as usize]
	}

	/// The stock's spelling.
	pub const fn name(self) -> &'static str {
		self.row().name
	}

	/// The native category the same lines go under.
	pub const fn native_name(self) -> &'static str {
		self.row().native
	}

	/// The level the category starts at in a process of this role (spec LG4).
	pub const fn default_level(self, role: Role) -> StockLevel {
		match role {
			Role::Client => self.row().client_default,
			Role::Server => self.row().server_default,
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn there_are_seventy_six_categories() {
		assert_eq!(STOCK_CATEGORY_COUNT, 76);
	}

	#[test]
	fn lookup_by_stock_name_is_case_sensitive() {
		assert_eq!(
			StockCategory::by_name("Zombie").map(|c| c.name()),
			Some("Zombie")
		);
		assert_eq!(StockCategory::by_name("zombie"), None);
		assert_eq!(StockCategory::by_name("Bogus"), None);
	}

	#[test]
	fn a_native_name_finds_its_stock_category() {
		let network = StockCategory::by_native_name("net").unwrap();
		assert_eq!(network.name(), "Network");
		assert_eq!(StockCategory::by_native_name("nav.path"), None);
	}

	#[test]
	fn the_start_up_levels_of_the_six_categories_on_by_default() {
		let on: Vec<_> = StockCategory::all()
			.filter(|c| c.default_level(Role::Client) == StockLevel::General)
			.map(StockCategory::name)
			.collect();
		assert_eq!(
			on,
			[
				"General",
				"Network",
				"Lua",
				"Mod",
				"Multiplayer",
				"ClientCommand"
			]
		);
	}

	#[test]
	fn a_server_logs_the_warnings_of_every_other_category() {
		let counts = |level| {
			StockCategory::all()
				.filter(|c| c.default_level(Role::Server) == level)
				.count()
		};
		assert_eq!(counts(StockLevel::General), 6);
		assert_eq!(counts(StockLevel::Warning), 69);
		assert_eq!(counts(StockLevel::Off), 1);
	}

	#[test]
	fn stock_table_matches_the_spec_table() {
		let path = concat!(
			env!("CARGO_MANIFEST_DIR"),
			"/../../../spec/ui/logging-categories.tsv"
		);
		let Ok(text) = std::fs::read_to_string(path) else {
			return; // a source drop without the spec folder
		};
		let rows: Vec<Vec<&str>> = text
			.lines()
			.skip(1)
			.map(|l| l.split('\t').collect())
			.collect();
		assert_eq!(rows.len(), STOCK_CATEGORY_COUNT);
		for (row, category) in rows.iter().zip(StockCategory::all()) {
			assert_eq!(row[0], category.name());
			assert_eq!(row[5], category.native_name());
			let level = |text: &str| match text {
				"General" => StockLevel::General,
				"Warning" => StockLevel::Warning,
				_ => StockLevel::Off,
			};
			assert_eq!(
				level(row[1]),
				category.default_level(Role::Client),
				"{}",
				row[0]
			);
			assert_eq!(
				level(row[2]),
				category.default_level(Role::Server),
				"{}",
				row[0]
			);
		}
	}
}

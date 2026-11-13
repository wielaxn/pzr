//! The comic books: id, how many issues and whether the comic is in print (spec: sim/item-oncreate.md OC11).

use super::rows::TableRow;

/// One comic book of the registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ComicBook {
	pub id: String,
	/// How many issues the comic has; 0 for a one-off.
	pub issues: u32,
	pub in_print: bool,
}

impl ComicBook {
	pub(super) fn from_row(row: &TableRow) -> ComicBook {
		ComicBook {
			id: row.id.clone(),
			issues: row.a.parse().unwrap_or_default(),
			in_print: row.b == "true",
		}
	}
}

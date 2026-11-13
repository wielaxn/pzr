//! One row of the creation table file: table name, id, weight and the two free columns.

use pz_data::script::table_rows;

/// The weight of a row whose weight column is empty or not a number.
const DEFAULT_WEIGHT: u32 = 1;

/// A row of the table file. The meaning of `a` and `b` depends on the table (see the header of the file).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableRow {
	pub table: String,
	pub id: String,
	/// How many chances the row has in a weighted draw: the stated weight, or how many times the engine's list names it.
	pub weight: u32,
	pub a: String,
	pub b: String,
}

/// The rows of the file text, comments and the header left out.
pub(super) fn read_rows(text: &str) -> Vec<TableRow> {
	table_rows(text).filter_map(|cells| row_of(&cells)).collect()
}

fn row_of(cells: &[&str]) -> Option<TableRow> {
	let cell = |at: usize| cells.get(at).copied().unwrap_or_default();
	if cell(0).is_empty() || cell(1).is_empty() {
		return None;
	}
	Some(TableRow {
		table: cell(0).to_owned(),
		id: cell(1).to_owned(),
		weight: cell(2).parse().unwrap_or(DEFAULT_WEIGHT),
		a: cell(3).to_owned(),
		b: cell(4).to_owned(),
	})
}

//! Reading the small spec tables (`spec/data/erosion-*.tsv`): tab separated, `#` lines are comments, the first other
//! line names the columns.

use crate::error::ErosionError;

/// The data rows of a table, each with its line number, split at tabs. Comment and blank lines are skipped, and so is
/// the header line.
pub fn data_rows(text: &str) -> impl Iterator<Item = (usize, Vec<&str>)> {
	text.lines()
		.enumerate()
		.filter(|(_, line)| !line.starts_with('#') && !line.trim().is_empty())
		.skip(1)
		.map(|(index, line)| (index + 1, line.split('\t').collect()))
}

/// An error for one line of the named table.
pub fn bad(table: &'static str, line: usize, reason: impl Into<String>) -> ErosionError {
	ErosionError::BadTable {
		table,
		line,
		reason: reason.into(),
	}
}

/// The whole number in column `column` of a row.
pub fn whole(
	table: &'static str,
	line: usize,
	row: &[&str],
	column: usize,
) -> Result<i64, ErosionError> {
	let text = field(table, line, row, column)?;
	text.trim().parse().map_err(|_| {
		bad(
			table,
			line,
			format!("column {column} is not a whole number: {text:?}"),
		)
	})
}

/// The 32-bit float in column `column` of a row.
pub fn float(
	table: &'static str,
	line: usize,
	row: &[&str],
	column: usize,
) -> Result<f32, ErosionError> {
	let text = field(table, line, row, column)?;
	text.trim().parse().map_err(|_| {
		bad(
			table,
			line,
			format!("column {column} is not a number: {text:?}"),
		)
	})
}

/// The text in column `column` of a row.
pub fn field<'a>(
	table: &'static str,
	line: usize,
	row: &[&'a str],
	column: usize,
) -> Result<&'a str, ErosionError> {
	row.get(column)
		.copied()
		.ok_or_else(|| bad(table, line, format!("column {column} is missing")))
}

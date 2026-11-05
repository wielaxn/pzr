//! The error type of `pz-erosion`: a draw table that is missing or wrong, and a spec table that does not parse.

use std::fmt;

/// The command that makes the draw table file (spec `spec/data/erosion.md`, Constants).
pub const PREPARE_COMMAND: &str = "python3 tools/erosion_prepare.py";

/// Why erosion cannot start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErosionError {
	/// The draw table file does not exist.
	DrawTableMissing { path: String },
	/// The draw table file exists but cannot be read.
	DrawTableUnreadable { path: String, reason: String },
	/// The draw table does not have the 8,100 bytes of a 90 by 90 table.
	DrawTableWrongSize { found: usize },
	/// The draw table has the right size but not the right content (another build, or a damaged file).
	DrawTableWrongHash { found: String },
	/// A table of `spec/data/erosion-*.tsv` has a line that cannot be read.
	BadTable {
		table: &'static str,
		line: usize,
		reason: String,
	},
}

impl fmt::Display for ErosionError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			ErosionError::DrawTableMissing { path } => write!(
				f,
				"erosion draw table {path} is missing; run `{PREPARE_COMMAND}` to make it from your own install"
			),
			ErosionError::DrawTableUnreadable { path, reason } => write!(
				f,
				"erosion draw table {path} cannot be read ({reason}); run `{PREPARE_COMMAND}` to make it again"
			),
			ErosionError::DrawTableWrongSize { found } => write!(
				f,
				"erosion draw table has {found} bytes, expected {}; run `{PREPARE_COMMAND}` to make it again",
				crate::draw_table::TABLE_BYTES
			),
			ErosionError::DrawTableWrongHash { found } => write!(
				f,
				"erosion draw table has the wrong content (SHA-256 {found}); it belongs to another game build or is damaged: run `{PREPARE_COMMAND}` to make it again"
			),
			ErosionError::BadTable {
				table,
				line,
				reason,
			} => write!(f, "erosion table {table}, line {line}: {reason}"),
		}
	}
}

impl std::error::Error for ErosionError {}

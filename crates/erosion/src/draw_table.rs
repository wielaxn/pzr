//! The draw table: 90 by 90 numbers from 0 to 99, one per world square position (spec `spec/data/erosion.md`, R1).
//!
//! The table is data of the user's own install. It is never part of the repository: a local prepare step
//! (`tools/erosion_prepare.py`) extracts it from the running game into `.local/cache/erosion/draw-table.bin`. Erosion
//! refuses to run without a table that has the right size and the right fingerprint, and never makes one up.

use std::path::Path;

use sha2::{Digest, Sha256};

use crate::error::ErosionError;

/// Where the prepare step writes the table, relative to the repository root.
pub const DEFAULT_TABLE_PATH: &str = ".local/cache/erosion/draw-table.bin";
/// Side of the table in squares (R1).
pub const TABLE_SIDE: usize = 90;
/// Size of the table file: one byte per value.
pub const TABLE_BYTES: usize = TABLE_SIDE * TABLE_SIDE;
/// SHA-256 of the 8,100 bytes (spec Constants). A fingerprint only: it cannot rebuild the table.
pub const TABLE_SHA256: &str = "ef2ff90d696f8434db218fd1d0f90b2f2c2025bbf708a7c9e16a4cecf7b688ab";
/// The largest value of the table.
pub const LARGEST_DRAW: u8 = 99;

/// The checked draw table.
#[derive(Clone, PartialEq, Eq)]
pub struct DrawTable {
	values: Box<[u8; TABLE_BYTES]>,
}

impl DrawTable {
	/// Reads the table file, refusing a missing file, a wrong size and a wrong fingerprint.
	pub fn load(path: &Path) -> Result<DrawTable, ErosionError> {
		let shown = path.display().to_string();
		let bytes = std::fs::read(path).map_err(|error| match error.kind() {
			std::io::ErrorKind::NotFound => ErosionError::DrawTableMissing {
				path: shown.clone(),
			},
			_ => ErosionError::DrawTableUnreadable {
				path: shown.clone(),
				reason: error.to_string(),
			},
		})?;
		DrawTable::from_bytes(&bytes)
	}

	/// Checks the bytes of a table file: 8,100 of them, with the fingerprint of the spec.
	pub fn from_bytes(bytes: &[u8]) -> Result<DrawTable, ErosionError> {
		let values: Box<[u8; TABLE_BYTES]> = bytes
			.to_vec()
			.into_boxed_slice()
			.try_into()
			.map_err(|_| ErosionError::DrawTableWrongSize { found: bytes.len() })?;
		let found = hex(&Sha256::digest(bytes));
		if found != TABLE_SHA256 {
			return Err(ErosionError::DrawTableWrongHash { found });
		}
		Ok(DrawTable { values })
	}

	/// The draw number of the world square (x, y): the entry at row `|y| mod 90`, column `|x| mod 90` (R1).
	pub fn draw_number(&self, x: i32, y: i32) -> u8 {
		let row = (y.unsigned_abs() as usize) % TABLE_SIDE;
		let column = (x.unsigned_abs() as usize) % TABLE_SIDE;
		self.values[row * TABLE_SIDE + column]
	}
}

impl std::fmt::Debug for DrawTable {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		f.write_str("DrawTable(8100 values)")
	}
}

fn hex(bytes: &[u8]) -> String {
	bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
impl DrawTable {
	/// A table with one value everywhere, so tests need not have the user's table.
	pub(crate) fn uniform(value: u8) -> DrawTable {
		DrawTable {
			values: Box::new([value; TABLE_BYTES]),
		}
	}

	/// A table whose entry at row `y`, column `x` is `entry(x, y)`.
	pub(crate) fn from_fn(entry: impl Fn(usize, usize) -> u8) -> DrawTable {
		let mut values = Box::new([0u8; TABLE_BYTES]);
		for (index, value) in values.iter_mut().enumerate() {
			*value = entry(index % TABLE_SIDE, index / TABLE_SIDE);
		}
		DrawTable { values }
	}
}

#[cfg(test)]
mod tests;

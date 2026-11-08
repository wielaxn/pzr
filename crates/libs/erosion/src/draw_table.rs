//! The draw table: 90 by 90 numbers from 0 to 99, one per world square position (spec `spec/data/erosion.md`, R1).
//!
//! The table is data of the user's own install. It is never part of the repository: a local prepare step
//! (`tools/erosion_prepare.py`) extracts it from the running game into `.local/cache/erosion/draw-table.bin`. Erosion
//! refuses to run without a table that has the right size and the right fingerprint, and never makes one up.

use std::path::Path;

use pz_core::hash::sha256_hex;

use crate::error::ErosionError;

/// Where the prepare step writes the table, relative to the repository root.
pub const DEFAULT_TABLE_PATH: &str = ".local/cache/erosion/draw-table.bin";
/// Side of the table in squares (R1).
pub const TABLE_SIDE: usize = 90;
/// Size of the table file: one byte per value.
pub const TABLE_BYTES: usize = TABLE_SIDE * TABLE_SIDE;
/// SHA-256 of the 8,100 bytes (spec Constants). A fingerprint only: it cannot rebuild the table.
pub const TABLE_SHA256: &str = "ef2ff90d696f8434db218fd1d0f90b2f2c2025bbf708a7c9e16a4cecf7b688ab";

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
		let found = sha256_hex(bytes);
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
mod tests {
	use std::path::Path;

	use super::*;

	#[test]
	fn a_file_of_the_wrong_size_is_refused() {
		for size in [0, 1, TABLE_BYTES - 1, TABLE_BYTES + 1, 2 * TABLE_BYTES] {
			let error = DrawTable::from_bytes(&vec![7; size]).unwrap_err();
			assert_eq!(error, ErosionError::DrawTableWrongSize { found: size });
		}
	}

	#[test]
	fn a_file_of_the_right_size_with_other_content_is_refused() {
		let error = DrawTable::from_bytes(&[0; TABLE_BYTES]).unwrap_err();
		assert!(matches!(error, ErosionError::DrawTableWrongHash { .. }));
	}

	#[test]
	fn a_refusal_names_the_prepare_step() {
		let errors = [
			DrawTable::from_bytes(&[1, 2, 3]).unwrap_err(),
			DrawTable::from_bytes(&[0; TABLE_BYTES]).unwrap_err(),
			DrawTable::load(Path::new("no/such/folder/draw-table.bin")).unwrap_err(),
		];
		for error in errors {
			assert!(
				error.to_string().contains("tools/erosion_prepare.py"),
				"{error}"
			);
		}
	}

	#[test]
	fn a_missing_file_is_reported_as_missing() {
		let error = DrawTable::load(Path::new("no/such/folder/draw-table.bin")).unwrap_err();
		assert!(matches!(error, ErosionError::DrawTableMissing { .. }));
	}

	#[test]
	fn a_path_that_cannot_be_read_is_reported_as_unreadable() {
		let folder = std::env::temp_dir();
		let error = DrawTable::load(&folder).unwrap_err();
		assert!(
			matches!(error, ErosionError::DrawTableUnreadable { .. }),
			"{error:?}"
		);
	}

	#[test]
	fn the_draw_number_is_the_entry_at_row_y_and_column_x_modulo_90() {
		let table = DrawTable::from_fn(|x, y| ((y * 10 + x) % 100) as u8);
		assert_eq!(table.draw_number(5, 3), 35);
		assert_eq!(table.draw_number(0, 0), 0);
		assert_eq!(table.draw_number(89, 89), ((89 * 10 + 89) % 100) as u8);
		assert_eq!(table.draw_number(95, 93), table.draw_number(5, 3));
		assert_eq!(
			table.draw_number(90 * 100 + 5, 90 * 7 + 3),
			table.draw_number(5, 3)
		);
	}

	#[test]
	fn mirrored_squares_use_the_same_cell() {
		let table = DrawTable::from_fn(|x, y| ((y * 7 + x * 3) % 100) as u8);
		assert_eq!(table.draw_number(-5, -3), table.draw_number(5, 3));
		assert!(
			table.draw_number(i32::MIN, i32::MAX) < 100,
			"extreme coordinates do not panic"
		);
	}

	#[test]
	fn the_users_own_table_loads_when_the_prepare_step_has_run() {
		let path = Path::new(env!("CARGO_MANIFEST_DIR"))
			.join("../../../")
			.join(DEFAULT_TABLE_PATH);
		if !path.is_file() {
			eprintln!("skipped: {} not made by the prepare step", path.display());
			return;
		}
		let table = DrawTable::load(&path).expect("the prepare step's file passes the fingerprint");
		const LARGEST_DRAW: u8 = 99;
		assert!(table.draw_number(10657, 9344) <= LARGEST_DRAW);
	}
}

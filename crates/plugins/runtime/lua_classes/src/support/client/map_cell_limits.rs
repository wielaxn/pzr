//! The cell limits of the meta grid: the lowest and highest cell of the maps the world is made of (spec/sim/live-start.md LS31, LS5), read from the
//! names of the cell header files of the map folders.

use std::path::Path;

use pz_data_maps::grid::{
	CellPos, HEADER_PREFIX, HEADER_SUFFIX, LEGACY_CELL_SQUARES, cell_of_file_name,
};

use super::map_folders::{MAPS_FOLDER, map_setting_folders};

/// The lowest and highest cell of a map in each direction, both ends inside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellLimits {
	pub min_x: i32,
	pub max_x: i32,
	pub min_y: i32,
	pub max_y: i32,
}

impl CellLimits {
	/// The limits that hold every cell given; none for no cells.
	pub fn around(cells: impl IntoIterator<Item = CellPos>) -> Option<CellLimits> {
		cells.into_iter().fold(None, |limits, (x, y)| {
			Some(match limits {
				None => CellLimits {
					min_x: x,
					max_x: x,
					min_y: y,
					max_y: y,
				},
				Some(l) => CellLimits {
					min_x: l.min_x.min(x),
					max_x: l.max_x.max(x),
					min_y: l.min_y.min(y),
					max_y: l.max_y.max(y),
				},
			})
		})
	}

	/// How many cells the limits span along x.
	pub fn width(&self) -> i32 {
		self.max_x - self.min_x + 1
	}

	/// The squares the cells cover (a cell is 300 squares wide, the size of the map files' cells): the lowest square and the square after the highest,
	/// per axis.
	pub fn squares(&self) -> ((i32, i32), (i32, i32)) {
		let low = (self.min_x * LEGACY_CELL_SQUARES, self.min_y * LEGACY_CELL_SQUARES);
		let high = ((self.max_x + 1) * LEGACY_CELL_SQUARES, (self.max_y + 1) * LEGACY_CELL_SQUARES);
		(low, high)
	}

	/// How many cells the limits span along y.
	pub fn height(&self) -> i32 {
		self.max_y - self.min_y + 1
	}
}

/// The cells that have a header file in one map folder.
fn cells_of_folder(folder: &Path) -> Vec<CellPos> {
	let Ok(listing) = std::fs::read_dir(folder) else {
		return Vec::new();
	};
	listing
		.flatten()
		.filter_map(|entry| {
			let name = entry.file_name();
			cell_of_file_name(&name.to_string_lossy(), HEADER_PREFIX, HEADER_SUFFIX)
		})
		.collect()
}

/// The limits of the maps a world map setting names; none when the setting names no map with a cell.
pub fn cell_limits(
	install: &Path,
	setting: &str,
) -> Option<CellLimits> {
	let folders = map_setting_folders(install, setting).ok()?;
	let maps = install.join(MAPS_FOLDER);
	CellLimits::around(folders.iter().flat_map(|folder| cells_of_folder(&maps.join(folder))))
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_limits_hold_every_cell() {
		let limits = CellLimits::around([(3, 7), (-2, 9), (5, 1)]).unwrap();
		assert_eq!((limits.min_x, limits.max_x, limits.min_y, limits.max_y), (-2, 5, 1, 9));
		assert_eq!((limits.width(), limits.height()), (8, 9));
	}

	#[test]
	fn the_squares_of_the_limits_are_whole_cells_of_three_hundred() {
		let limits = CellLimits::around([(1, 2), (3, 4)]).unwrap();
		assert_eq!(limits.squares(), ((300, 600), (1200, 1500)));
	}

	#[test]
	fn no_cells_give_no_limits() {
		assert_eq!(CellLimits::around([]), None);
	}

	#[test]
	fn a_folder_that_is_not_there_has_no_cells() {
		assert!(cells_of_folder(Path::new("/nowhere/at/all")).is_empty());
	}
}

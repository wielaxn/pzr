//! Tilesets and data sets shared by the tile companion files (spec tile-definitions.md C1, C3): a tile is addressed
//! by its tileset name and its column and row on the sheet.

use super::grammar::CompanionBlock;

/// C1: the sheet has 8 columns; tiles of a tileset are kept in order of column + 8 row.
const SHEET_COLUMNS: i64 = 8;

/// One tile of a tileset.
#[derive(Debug, Clone, PartialEq)]
pub struct TileEntry<T> {
	pub column: i32,
	pub row: i32,
	pub tile: T,
}

/// A `tileset` block: its name and its tiles in sheet order.
#[derive(Debug, Clone, PartialEq)]
pub struct Tileset<T> {
	pub name: String,
	pub tiles: Vec<TileEntry<T>>,
}

impl<T> Tileset<T> {
	/// C1: a tile that sorts before an earlier one is placed before it; a tile equal in order goes after.
	fn insert(&mut self, column: i32, row: i32, tile: T) {
		let order = |c: i32, r: i32| i64::from(c) + SHEET_COLUMNS * i64::from(r);
		let at = self
			.tiles
			.partition_point(|t| order(t.column, t.row) <= order(column, row));
		self.tiles.insert(at, TileEntry { column, row, tile });
	}

	pub fn get(&self, column: i32, row: i32) -> Option<&T> {
		self.tiles
			.iter()
			.find(|t| t.column == column && t.row == row)
			.map(|t| &t.tile)
	}
}

/// The tilesets one source (`game` or a mod) gives a manager.
#[derive(Debug, Clone, PartialEq)]
pub struct TileDataSet<T> {
	pub source: String,
	pub tilesets: Vec<Tileset<T>>,
}

impl<T> TileDataSet<T> {
	pub fn empty(source: &str) -> TileDataSet<T> {
		TileDataSet {
			source: source.to_owned(),
			tilesets: Vec::new(),
		}
	}

	/// C3 (quirk Q069): a lookup by one data set finds only the first tileset of a name.
	pub fn tile(&self, tileset: &str, column: i32, row: i32) -> Option<&T> {
		self.tilesets
			.iter()
			.find(|t| t.name == tileset)?
			.get(column, row)
	}

	/// C3: the tile in any tileset block of the name, first block first (the merged view).
	pub fn tile_in_any_block(&self, tileset: &str, column: i32, row: i32) -> Option<&T> {
		self.tilesets
			.iter()
			.filter(|t| t.name == tileset)
			.find_map(|t| t.get(column, row))
	}

	/// Every tile as (tileset name, column, row, tile), in file order.
	pub fn all_tiles(&self) -> impl Iterator<Item = (&str, i32, i32, &T)> + '_ {
		self.tilesets.iter().flat_map(|set| {
			set.tiles
				.iter()
				.map(move |t| (set.name.as_str(), t.column, t.row, &t.tile))
		})
	}

	pub fn tile_count(&self) -> usize {
		self.tilesets.iter().map(|t| t.tiles.len()).sum()
	}
}

/// The result of reading one file: the data set and the problems logged (an unreadable version, a read error that
/// ended the reading).
pub type FileRead<T> = (TileDataSet<T>, Vec<String>);

/// C1: the tilesets of a file's top block. `read_tile` turns a `tile` block of the named tileset into its address and value, `None` to
/// drop the tile, or an error text that ends the reading of the file (what was read before is kept).
pub fn read_tilesets<T>(
	source: &str,
	top: &CompanionBlock,
	mut read_tile: impl FnMut(&str, &CompanionBlock) -> Result<Option<((i32, i32), T)>, String>,
) -> FileRead<T> {
	let mut set = TileDataSet::empty(source);
	let mut problems = Vec::new();
	'file: for block in top.children_of("tileset") {
		let Some(name) = block.value("name") else {
			problems.push("a tileset has no name".to_owned());
			break;
		};
		let mut tileset = Tileset {
			name: name.to_owned(),
			tiles: Vec::new(),
		};
		for tile in block.children_of("tile") {
			match read_tile(name, tile) {
				Ok(Some(((column, row), value))) => tileset.insert(column, row, value),
				Ok(None) => {}
				Err(problem) => {
					problems.push(format!("tileset {name}: {problem}"));
					set.tilesets.push(tileset);
					break 'file;
				}
			}
		}
		set.tilesets.push(tileset);
	}
	(set, problems)
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::tiles::companion::grammar::read_companion_text;

	fn tiles_of(text: &str) -> FileRead<String> {
		let top = read_companion_text(text).unwrap();
		read_tilesets("game", &top, |_, tile| {
			let xy = tile.value("xy").ok_or("no address")?;
			let (c, r) = xy.split_once(' ').ok_or("bad address")?;
			let bad = |_| "bad number".to_owned();
			Ok(Some((
				(c.parse().map_err(bad)?, r.parse().map_err(bad)?),
				tile.value("v").unwrap_or("").to_owned(),
			)))
		})
	}

	#[test]
	fn tiles_are_kept_in_sheet_order_and_only_the_first_block_of_a_name_answers_a_set_lookup() {
		let (set, problems) = tiles_of(
			"f { tileset { name = a, tile { xy = 1 1, v = late }, tile { xy = 3 0, v = early } }
                 tileset { name = a, tile { xy = 0 3, v = second } } }",
		);
		assert!(problems.is_empty());
		let order: Vec<_> = set
			.all_tiles()
			.map(|(_, c, r, v)| (c, r, v.as_str()))
			.collect();
		assert_eq!(order, [(3, 0, "early"), (1, 1, "late"), (0, 3, "second")]);
		assert_eq!(
			set.tile("a", 0, 3),
			None,
			"the second block is not found by the set"
		);
		assert_eq!(
			set.tile_in_any_block("a", 0, 3).map(String::as_str),
			Some("second")
		);
		assert_eq!(set.tile("a", 3, 0).map(String::as_str), Some("early"));
		assert_eq!(set.tile_count(), 3);
	}

	#[test]
	fn a_read_error_keeps_what_was_read_before_and_stops() {
		let (set, problems) = tiles_of(
            "f { tileset { name = a, tile { xy = 0 0, v = ok }, tile { xy = x y, v = bad }, tile { xy = 1 0, v = lost } }
                 tileset { name = b, tile { xy = 0 0 } } }",
        );
		assert_eq!(problems.len(), 1);
		assert_eq!(set.tile_count(), 1);
		assert_eq!(set.tilesets.len(), 1);
	}
}

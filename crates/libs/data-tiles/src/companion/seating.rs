//! `seating.txt` (spec tile-definitions.md C1 to C3): where a character sits on a tile.

use super::grammar::{
	AddressForm, CompanionBlock, NumberForm, read_address, read_companion_text, read_version,
};
use super::tileset::{FileRead, TileDataSet, read_tilesets};

/// C2: the accepted versions, and the first one that writes `C R` addresses and whole-number translations.
const FIRST_VERSION: i32 = 1;
const LAST_VERSION: i32 = 3;
const BLANK_SEPARATED_FROM_VERSION: i32 = 3;
/// C2: version 1 counts columns and rows from 1.
const COUNTS_FROM_ONE_VERSION: i32 = 1;
/// C3: the id of the position a tile of an old version gets from `translateX`, `translateY`, `translateZ`.
const DEFAULT_POSITION_ID: &str = "default";
const OLD_TRANSLATE_KEYS: [&str; 3] = ["translateX", "translateY", "translateZ"];
const POSITION_KIND: &str = "position";
const PROPERTIES_KIND: &str = "properties";

/// One place to sit: the direction word (`S`, `E`, `N`, `W`) and where, with its own text properties.
#[derive(Debug, Clone, PartialEq)]
pub struct SeatPosition {
	pub id: String,
	pub translate: [f32; 3],
	pub properties: Vec<(String, String)>,
}

/// The positions of a tile and its text properties (`BlockLeft`, `BlockRight`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SeatTile {
	pub positions: Vec<SeatPosition>,
	pub properties: Vec<(String, String)>,
}

impl SeatTile {
	/// C3: a tile with no position and no property adds nothing to the merged view.
	pub fn is_empty(&self) -> bool {
		self.positions.is_empty() && self.properties.is_empty()
	}

	pub fn property(&self, key: &str) -> Option<&str> {
		self.properties
			.iter()
			.rev()
			.find(|(k, _)| k == key)
			.map(|(_, v)| v.as_str())
	}
}

pub type SeatingSet = TileDataSet<SeatTile>;

/// C1 to C3: reads one seating file as a data set. A missing version or one out of range gives an empty set and a
/// problem.
pub fn read_seating(source: &str, text: &str) -> FileRead<SeatTile> {
	let Some(top) = read_companion_text(text) else {
		return (TileDataSet::empty(source), Vec::new());
	};
	let version = match read_version(&top) {
		Some(v) if (FIRST_VERSION..=LAST_VERSION).contains(&v) => v,
		other => {
			let problem = format!("seating: version {other:?} is not read");
			return (TileDataSet::empty(source), vec![problem]);
		}
	};
	let blank_separated = version >= BLANK_SEPARATED_FROM_VERSION;
	let (address, numbers) = if blank_separated {
		(
			AddressForm::SeparatedByBlank,
			NumberForm::TenThousandthsSeparatedByBlank,
		)
	} else {
		(AddressForm::JoinedByX, NumberForm::DecimalJoinedByX)
	};
	read_tilesets(source, &top, |_, tile| {
		let text = tile.value("xy").ok_or("a tile has no xy")?;
		let (mut column, mut row) =
			read_address(text, address).ok_or_else(|| format!("bad tile address {text:?}"))?;
		if version == COUNTS_FROM_ONE_VERSION {
			(column, row) = (column - 1, row - 1);
		}
		let seat = read_tile(tile, numbers, !blank_separated)?;
		Ok(Some(((column, row), seat)))
	})
}

fn read_tile(
	tile: &CompanionBlock,
	numbers: NumberForm,
	old_version: bool,
) -> Result<SeatTile, String> {
	let mut seat = SeatTile::default();
	for block in &tile.children {
		match block.kind.as_str() {
			POSITION_KIND => seat.positions.extend(read_position(block, numbers)?),
			PROPERTIES_KIND => merge_pairs(&mut seat.properties, block.pairs()),
			_ => {}
		}
	}
	if old_version {
		seat.positions
			.extend(position_from_old_keys(&mut seat.properties, numbers)?);
	}
	Ok(seat)
}

/// C3: a position needs a non-blank id; without a `translate` it is at 0, 0, 0.
fn read_position(
	block: &CompanionBlock,
	numbers: NumberForm,
) -> Result<Option<SeatPosition>, String> {
	let id = block.value("id").unwrap_or("").trim();
	if id.is_empty() {
		return Ok(None);
	}
	let translate = match block.value("translate") {
		Some(text) => numbers
			.read_vector(text)
			.ok_or_else(|| format!("bad translate {text:?}"))?,
		None => [0.0; 3],
	};
	let properties = block
		.children_of(PROPERTIES_KIND)
		.flat_map(CompanionBlock::pairs)
		.collect();
	Ok(Some(SeatPosition {
		id: id.to_owned(),
		translate,
		properties,
	}))
}

/// C3: in versions below 3 a tile `properties` block with `translateX`, `translateY` or `translateZ` makes one
/// position with id `default` and loses those keys.
fn position_from_old_keys(
	properties: &mut Vec<(String, String)>,
	numbers: NumberForm,
) -> Result<Option<SeatPosition>, String> {
	if !properties
		.iter()
		.any(|(k, _)| OLD_TRANSLATE_KEYS.contains(&k.as_str()))
	{
		return Ok(None);
	}
	let mut translate = [0.0; 3];
	for (slot, key) in translate.iter_mut().zip(OLD_TRANSLATE_KEYS) {
		if let Some((_, value)) = properties.iter().rev().find(|(k, _)| k == key) {
			*slot = numbers
				.read_number(value)
				.ok_or_else(|| format!("bad {key} {value:?}"))?;
		}
	}
	properties.retain(|(k, _)| !OLD_TRANSLATE_KEYS.contains(&k.as_str()));
	Ok(Some(SeatPosition {
		id: DEFAULT_POSITION_ID.to_owned(),
		translate,
		properties: Vec::new(),
	}))
}

/// Later pairs of a key replace earlier ones.
fn merge_pairs(into: &mut Vec<(String, String)>, pairs: Vec<(String, String)>) {
	for (key, value) in pairs {
		match into.iter_mut().find(|(k, _)| *k == key) {
			Some(existing) => existing.1 = value,
			None => into.push((key, value)),
		}
	}
}

/// The seating data sets in list order: the enabled mods in their order, then the stock set `game` last.
#[derive(Debug, Clone, Default)]
pub struct SeatingManager {
	pub sets: Vec<SeatingSet>,
}

impl SeatingManager {
	/// C3: the merged view: the first set, in list order, that has a non-empty tile at the address in any of its
	/// tileset blocks of the name. A mod's tile beats the stock tile.
	pub fn tile(&self, tileset: &str, column: i32, row: i32) -> Option<&SeatTile> {
		self.sets
			.iter()
			.filter_map(|set| set.tile_in_any_block(tileset, column, row))
			.find(|tile| !tile.is_empty())
	}

	/// The number of positions of the merged tile, 0 when there is none.
	pub fn position_count(&self, tileset: &str, column: i32, row: i32) -> usize {
		self.tile(tileset, column, row)
			.map_or(0, |t| t.positions.len())
	}

	/// A text property of the merged tile.
	pub fn tile_property(&self, tileset: &str, column: i32, row: i32, key: &str) -> Option<&str> {
		self.tile(tileset, column, row)?.property(key)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const VERSION_3: &str = "seating { VERSION = 3,
        tileset { name = chair_01,
            tile { xy = 0 0, position { id = S, translate = 988 1351 848, } }
            tile { xy = 1 0, position { id = E, translate = 961 1309 210, properties { Flip = yes, } }
                             position { id = , translate = 1 2 3, }
                             position { id = N, }
                             properties { BlockLeft = true, BlockRight = false, } }
        } }";

	#[test]
	fn version_3_reads_blank_separated_addresses_and_scales_translations() {
		let (set, problems) = read_seating("game", VERSION_3);
		assert!(problems.is_empty());
		let first = set.tile("chair_01", 0, 0).unwrap();
		assert_eq!(first.positions[0].id, "S");
		assert_eq!(first.positions[0].translate, [0.0988, 0.1351, 0.0848]);
		let second = set.tile("chair_01", 1, 0).unwrap();
		let ids: Vec<_> = second.positions.iter().map(|p| p.id.as_str()).collect();
		assert_eq!(ids, ["E", "N"], "a position without an id is dropped");
		assert_eq!(
			second.positions[1].translate, [0.0; 3],
			"a missing translate is 0, 0, 0"
		);
		assert_eq!(
			second.positions[0].properties,
			[("Flip".to_owned(), "yes".to_owned())]
		);
		assert_eq!(second.property("BlockLeft"), Some("true"));
		assert_eq!(second.property("Missing"), None);
	}

	#[test]
	fn old_versions_use_x_addresses_decimals_and_the_default_position() {
		let text = "seating { VERSION = 1, tileset { name = old,
            tile { xy = 2x3, position { id = W, translate = 0.5x0.25x1, } }
            tile { xy = 1x1, properties { translateX = 0.1, translateY = 0.2, translateZ = 0.3, BlockLeft = true, } } } }";
		let (set, problems) = read_seating("game", text);
		assert!(problems.is_empty());
		let seat = set.tile("old", 1, 2).unwrap();
		assert_eq!(
			seat.positions[0].translate,
			[0.5, 0.25, 1.0],
			"version 1 counts from 1"
		);
		let default = set.tile("old", 0, 0).unwrap();
		assert_eq!(default.positions[0].id, "default");
		assert_eq!(default.positions[0].translate, [0.1, 0.2, 0.3]);
		assert_eq!(
			default.properties,
			[("BlockLeft".to_owned(), "true".to_owned())]
		);
		let v2 = text.replace("VERSION = 1", "VERSION = 2");
		assert!(
			read_seating("game", &v2).0.tile("old", 2, 3).is_some(),
			"version 2 counts from 0"
		);
	}

	#[test]
	fn a_file_with_no_version_or_one_out_of_range_is_not_read() {
		for text in [
			"seating { tileset { name = a, } }",
			"seating { VERSION = 4, tileset { name = a, } }",
			"seating { VERSION = 0, }",
			"seating { VERSION = x, }",
		] {
			let (set, problems) = read_seating("game", text);
			assert_eq!((set.tilesets.len(), problems.len()), (0, 1), "{text}");
		}
		assert_eq!(
			read_seating("game", "").1.len(),
			0,
			"an empty file gives an empty set quietly"
		);
	}

	#[test]
	fn a_bad_number_ends_the_reading_and_keeps_the_earlier_tiles() {
		let text = "seating { VERSION = 3, tileset { name = a,
            tile { xy = 0 0, position { id = S, translate = 1 2 3, } }
            tile { xy = 1 0, position { id = S, translate = 1 2 x, } }
            tile { xy = 2 0, position { id = S, } } } }";
		let (set, problems) = read_seating("game", text);
		assert_eq!(set.tile_count(), 1);
		assert_eq!(problems.len(), 1);
	}

	#[test]
	fn the_merged_view_finds_both_blocks_of_a_name_and_the_first_set_wins() {
		let stock = "seating { VERSION = 3,
            tileset { name = t, tile { xy = 0 0, position { id = S, translate = 1 1 1, } } }
            tileset { name = t, tile { xy = 0 1, position { id = E, translate = 2 2 2, } } } }";
		let modded = "seating { VERSION = 3, tileset { name = t,
            tile { xy = 0 0, position { id = N, translate = 3 3 3, } position { id = W, } }
            tile { xy = 0 2, properties { BlockLeft = true, } } tile { xy = 0 3, } } }";
		let manager = SeatingManager {
			sets: vec![read_seating("mod", modded).0, read_seating("game", stock).0],
		};
		assert_eq!(
			manager.position_count("t", 0, 0),
			2,
			"the mod's tile beats the stock tile"
		);
		assert_eq!(
			manager.tile("t", 0, 1).unwrap().positions[0].id,
			"E",
			"the second stock block is in the view"
		);
		assert_eq!(manager.tile_property("t", 0, 2, "BlockLeft"), Some("true"));
		assert_eq!(
			manager.position_count("t", 0, 3),
			0,
			"an empty tile adds nothing"
		);
		assert_eq!(manager.position_count("nope", 0, 0), 0);
		let stock_only = &manager.sets[1];
		assert!(
			stock_only.tile("t", 0, 1).is_none(),
			"a set lookup finds only the first block (quirk Q069)"
		);
	}
}

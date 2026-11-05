//! Re-dressing what the map left on a square (spec R14 to R17): stand-ins and finished objects of the map become
//! erosion objects. Each rule looks at the objects from the last to the second (the first is the floor).

use super::{
	Decision, SquareInput, SquareNumbers, kind_from_list, number_after, replacing, staying,
};
use crate::category::Category;
use crate::kinds::{SIZE_EXTRA_EXTRA_LARGE, SIZE_EXTRA_LARGE, SIZE_JUMBO};
use crate::position::pick;
use crate::record::Record;
use crate::tables::SpecTables;

const JUMBO_STAND_IN_PREFIX: &str = "jumbo_tree_01";
const SMALL_STAND_IN_PREFIX: &str = "vegetation_trees_01_";
const FOLIAGE_PREFIX: &str = "vegetation_foliage";
const MAP_BUSH_PREFIX: &str = "f_bushes_1_";
const MAP_PLANT_PREFIX: &str = "d_plants_1_";
const GROUND_COVER_PREFIX: &str = "vegetation_groundcover_01_";
const GRASS_OVERLAY_PREFIX: &str = "blends_grassoverlays_01_";
const NEW_GRASS_PREFIX: &str = "e_newgrass_1_";

/// R14: a stand-in tree gets its last step from the noise value: `high` from this value up, `low` below it.
const STAND_IN_NOISE_SPLIT: i32 = 51;
const JUMBO_LAST_STEP: (u8, u8) = (4, 5);
const SMALL_LAST_STEP: (u8, u8) = (2, 3);
/// R14: steps of the finished tree pictures.
const FINISHED_TREE_STEP: u8 = 3;
const JUMBO_LAST: u8 = 5;
const JUMBO_EVEN_STEP: u8 = 4;
const EXTRA_LARGE_STEP: u8 = 6;
const EXTRA_EXTRA_LARGE_STEP: u8 = 7;
/// R15: bush steps rise by one for every 60 noise values.
const BUSH_NOISE_PER_STEP: i32 = 60;
/// R15: a map bush picture number counts through this many kinds.
const MAP_BUSH_KINDS: u32 = 16;
const MAP_BUSH_STEP: u8 = 1;
/// R16: plant kinds by picture number.
const PLANT_ROW_WIDTH: u32 = 8;
const PLANT_SECOND_BLOCK_FIRST: u32 = 32;
const PLANT_THIRD_BLOCK_FIRST: u32 = 48;
/// R16: ground cover pictures 16 and 17 are one plant kind, 18 to 23 draw a kind from 24.
const GROUND_COVER_FIXED: std::ops::RangeInclusive<u32> = 16..=17;
const GROUND_COVER_FIXED_KIND: u8 = 21;
const GROUND_COVER_DRAWN: std::ops::RangeInclusive<u32> = 18..=23;
const PLANT_KINDS: usize = 24;
/// R17: grass picture numbers of the map overlays, in blocks.
const OVERLAY_BLOCKS: [(std::ops::RangeInclusive<u32>, u32); 3] =
	[(0..=21, 24), (22..=45, 48), (48..=69, 72)];
const GRASS_PICTURES_PER_BLOCK: u32 = 24;
const GRASS_COLUMNS_PER_ROW: u32 = 8;
/// R17: columns 0 to 5 of a row exist.
const GRASS_COLUMNS: u32 = 6;
const GRASS_LAST_STEP: u8 = 2;

/// R14: a tree stand-in or finished tree of the map.
pub(super) fn tree(
	tables: &SpecTables,
	square: &SquareInput<'_>,
	numbers: &SquareNumbers,
) -> Option<Decision> {
	for index in (1..square.objects.len()).rev() {
		let name = &square.objects[index];
		if let Some(decision) = tree_from_object(tables, numbers, index, name) {
			return Some(decision);
		}
	}
	None
}

fn tree_from_object(
	tables: &SpecTables,
	numbers: &SquareNumbers,
	index: usize,
	name: &str,
) -> Option<Decision> {
	if name.starts_with(JUMBO_STAND_IN_PREFIX) {
		return Some(stand_in_tree(tables, numbers, index, JUMBO_LAST_STEP));
	}
	if number_after(name, SMALL_STAND_IN_PREFIX).is_some() {
		return Some(stand_in_tree(tables, numbers, index, SMALL_LAST_STEP));
	}
	let (kind, last_step, step_reached) = finished_tree(tables, name)?;
	let record = Record {
		category: Category::Tree,
		kind,
		first_appearance: 0,
		last_step,
		step_reached,
	};
	Some(replacing(record, vec![index]))
}

/// A stand-in keeps its place and becomes a tree of a kind drawn from the soil's list.
fn stand_in_tree(
	tables: &SpecTables,
	numbers: &SquareNumbers,
	index: usize,
	last_steps: (u8, u8),
) -> Decision {
	let last_step = if numbers.noise_value < STAND_IN_NOISE_SPLIT {
		last_steps.0
	} else {
		last_steps.1
	};
	let record = Record {
		category: Category::Tree,
		kind: kind_from_list(tables, Category::Tree, numbers),
		first_appearance: 0,
		last_step,
		step_reached: last_step,
	};
	staying(record, index)
}

/// A finished tree picture of the map: the kind, its last step and the step it shows.
fn finished_tree(tables: &SpecTables, name: &str) -> Option<(u8, u8, u8)> {
	let (sheet, number) = name.rsplit_once('_')?;
	let number: u32 = number.parse().ok()?;
	if let Some(kind) = tables.kinds.tree_with_sheet(sheet) {
		return Some((kind as u8, FINISHED_TREE_STEP, FINISHED_TREE_STEP));
	}
	for (kind, tree) in tables.kinds.trees() {
		let kind = kind as u8;
		if tree.sheet_variant(SIZE_JUMBO).as_deref() == Some(sheet) {
			let step = if number.is_multiple_of(2) {
				JUMBO_EVEN_STEP
			} else {
				JUMBO_LAST
			};
			return Some((kind, JUMBO_LAST, step));
		}
		if tree.sheet_variant(SIZE_EXTRA_LARGE).as_deref() == Some(sheet) {
			return Some((kind, EXTRA_LARGE_STEP, EXTRA_LARGE_STEP));
		}
		if tree.sheet_variant(SIZE_EXTRA_EXTRA_LARGE).as_deref() == Some(sheet) {
			return Some((kind, EXTRA_EXTRA_LARGE_STEP, EXTRA_EXTRA_LARGE_STEP));
		}
	}
	None
}

/// R15: foliage stand-ins and finished bushes of the map. All of them are removed; the lowest one's values win.
pub(super) fn bush(
	tables: &SpecTables,
	square: &SquareInput<'_>,
	numbers: &SquareNumbers,
) -> Option<Decision> {
	let mut removed = Vec::new();
	let mut record = None;
	for index in (1..square.objects.len()).rev() {
		let name = &square.objects[index];
		if name.starts_with(FOLIAGE_PREFIX) {
			record = Some(foliage_bush(tables, numbers));
			removed.push(index);
		} else if let Some(number) = number_after(name, MAP_BUSH_PREFIX) {
			record = Some(map_bush(number));
			removed.push(index);
		}
	}
	removed.reverse();
	record.map(|record| replacing(record, removed))
}

fn foliage_bush(tables: &SpecTables, numbers: &SquareNumbers) -> Record {
	let last_step = u8::try_from(numbers.noise_value / BUSH_NOISE_PER_STEP).unwrap_or(0);
	Record {
		category: Category::Bush,
		kind: kind_from_list(tables, Category::Bush, numbers),
		first_appearance: 0,
		last_step,
		step_reached: last_step,
	}
}

fn map_bush(picture_number: u32) -> Record {
	Record {
		category: Category::Bush,
		kind: (picture_number % MAP_BUSH_KINDS) as u8,
		first_appearance: 0,
		last_step: MAP_BUSH_STEP,
		step_reached: MAP_BUSH_STEP,
	}
}

/// R16: plant pictures and ground cover of the map. The first one found from the top is used.
pub(super) fn plant(square: &SquareInput<'_>, numbers: &SquareNumbers) -> Option<Decision> {
	for index in (1..square.objects.len()).rev() {
		let name = &square.objects[index];
		if let Some(number) = number_after(name, MAP_PLANT_PREFIX) {
			return Some(plant_decision(map_plant_kind(number), vec![index]));
		}
		if let Some(number) = number_after(name, GROUND_COVER_PREFIX) {
			let Some(kind) = ground_cover_kind(number, numbers) else {
				continue;
			};
			let mut removed = ground_cover_below(square, index);
			removed.push(index);
			return Some(plant_decision(kind, removed));
		}
	}
	None
}

fn plant_decision(kind: u8, removed: Vec<usize>) -> Decision {
	let record = Record {
		category: Category::Plant,
		kind,
		first_appearance: 0,
		last_step: 0,
		step_reached: 0,
	};
	replacing(record, removed)
}

/// The kind of a map plant picture: its place in a row, plus 8 for the second block and 16 for the third.
fn map_plant_kind(picture_number: u32) -> u8 {
	let block = if picture_number >= PLANT_THIRD_BLOCK_FIRST {
		2
	} else if picture_number >= PLANT_SECOND_BLOCK_FIRST {
		1
	} else {
		0
	};
	(picture_number % PLANT_ROW_WIDTH + block * PLANT_ROW_WIDTH) as u8
}

fn ground_cover_kind(picture_number: u32, numbers: &SquareNumbers) -> Option<u8> {
	if GROUND_COVER_FIXED.contains(&picture_number) {
		Some(GROUND_COVER_FIXED_KIND)
	} else if GROUND_COVER_DRAWN.contains(&picture_number) {
		Some(pick(numbers.draw, PLANT_KINDS) as u8)
	} else {
		None
	}
}

/// Every other ground cover object below the matched one (not the floor) goes with it.
fn ground_cover_below(square: &SquareInput<'_>, matched: usize) -> Vec<usize> {
	(1..matched)
		.filter(|&index| square.objects[index].starts_with(GROUND_COVER_PREFIX))
		.collect()
}

/// R17: a grass overlay of the map, or a finished grass picture, becomes grass in its place.
pub(super) fn grass(square: &SquareInput<'_>) -> Option<Decision> {
	for index in (1..square.objects.len()).rev() {
		let name = &square.objects[index];
		let Some(picture) = grass_picture_number(name) else {
			continue;
		};
		let position = picture % GRASS_PICTURES_PER_BLOCK;
		let (column, row) = (
			position % GRASS_COLUMNS_PER_ROW,
			position / GRASS_COLUMNS_PER_ROW,
		);
		if column >= GRASS_COLUMNS {
			continue;
		}
		let record = Record {
			category: Category::Grass,
			kind: column as u8,
			first_appearance: 0,
			last_step: GRASS_LAST_STEP,
			step_reached: GRASS_LAST_STEP - row as u8,
		};
		return Some(staying(record, index));
	}
	None
}

/// The grass picture number of a map overlay or of a finished grass object; `None` if the object is neither.
fn grass_picture_number(name: &str) -> Option<u32> {
	if let Some(overlay) = number_after(name, GRASS_OVERLAY_PREFIX) {
		return OVERLAY_BLOCKS
			.iter()
			.find(|(range, _)| range.contains(&overlay))
			.map(|(range, first_picture)| first_picture + (overlay - range.start()));
	}
	number_after(name, NEW_GRASS_PREFIX)
}

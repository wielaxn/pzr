//! New growth on a square with nothing but its floor (spec R20 to R22). One number serves all three tries.

use super::{Decision, SquareInput, SquareNumbers, kind_from_list, replacing};
use crate::category::Category;
use crate::position::pick;
use crate::record::Record;
use crate::tables::SpecTables;

/// R20: a draw is scaled to 101 options and compared with the chance in percent.
const GROWTH_DRAW_OPTIONS: usize = 101;
/// R20: first appearance of a tree is this minus the noise value; of a bush or plant, `BUSH_PLANT_APPEARANCE_BASE`.
const TREE_APPEARANCE_BASE: i32 = 130;
const BUSH_PLANT_APPEARANCE_BASE: i32 = 100;
/// R20: tree steps start at the noise value 50 and rise by one for every 17 noise values.
const TREE_STEP_START_NOISE: i32 = 50;
const TREE_NOISE_PER_STEP: i32 = 17;
/// R20: bush steps rise by one for every 60 noise values.
const BUSH_NOISE_PER_STEP: i32 = 60;
/// R20: a wall-type object may share the square with at most this many objects, floor included.
const OBJECTS_WITH_WALL: usize = 2;

pub(super) fn tree(
	tables: &SpecTables,
	square: &SquareInput<'_>,
	numbers: &SquareNumbers,
) -> Option<Decision> {
	let chance = tables.chances_at(numbers.noise_value).tree;
	if !plain_square(square) || chance == 0 || !draw_below(numbers, chance) {
		return None;
	}
	let steps_over_start = (numbers.noise_value - TREE_STEP_START_NOISE) / TREE_NOISE_PER_STEP;
	Some(new_record(
		tables,
		numbers,
		Category::Tree,
		1 + steps_over_start,
		TREE_APPEARANCE_BASE - numbers.noise_value,
	))
}

pub(super) fn bush(
	tables: &SpecTables,
	square: &SquareInput<'_>,
	numbers: &SquareNumbers,
) -> Option<Decision> {
	let chance = tables.chances_at(numbers.noise_value).bush;
	if !plain_square(square) || !draw_below(numbers, chance) {
		return None;
	}
	Some(new_record(
		tables,
		numbers,
		Category::Bush,
		numbers.noise_value / BUSH_NOISE_PER_STEP,
		BUSH_PLANT_APPEARANCE_BASE - numbers.noise_value,
	))
}

pub(super) fn plant(
	tables: &SpecTables,
	square: &SquareInput<'_>,
	numbers: &SquareNumbers,
) -> Option<Decision> {
	let chance = tables.chances_at(numbers.noise_value).plant;
	if !plain_square(square) || !draw_below(numbers, chance) {
		return None;
	}
	Some(new_record(
		tables,
		numbers,
		Category::Plant,
		0,
		BUSH_PLANT_APPEARANCE_BASE - numbers.noise_value,
	))
}

/// R20: nothing but the floor, or at most two objects when one of them is wall-type.
fn plain_square(square: &SquareInput<'_>) -> bool {
	let count = square.objects.len();
	count == 1 || (square.holds_wall && count <= OBJECTS_WITH_WALL)
}

/// R20: the square's number scaled to 101 options is below the chance.
fn draw_below(numbers: &SquareNumbers, chance_percent: u8) -> bool {
	pick(numbers.draw, GROWTH_DRAW_OPTIONS) < usize::from(chance_percent)
}

fn new_record(
	tables: &SpecTables,
	numbers: &SquareNumbers,
	category: Category,
	last_step: i32,
	first_appearance: i32,
) -> Decision {
	replacing(
		Record {
			category,
			kind: kind_from_list(tables, category, numbers),
			first_appearance,
			last_step: u8::try_from(last_step).unwrap_or(0),
			step_reached: 0,
		},
		Vec::new(),
	)
}

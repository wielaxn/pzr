//! The record decision for one square (spec `spec/data/erosion.md`, R10 to R23): which growth, if any, a natural
//! exterior square gets from its objects, noise value, draw number and soil class.
//!
//! The categories are tried in the order tree, bush, plant, grass; for each one its re-dress rule first (it looks at
//! the objects the map left on the square) and then its new-growth rule (a square with nothing but its floor). The
//! first that applies decides and the others are not tried (R13).

mod new_growth;
mod redress;

use crate::category::Category;
use crate::record::Record;
use crate::tables::SpecTables;

/// R15, R20: bush steps rise by one for every 60 noise values.
const BUSH_NOISE_PER_STEP: i32 = 60;
/// Only a floor picture of this tile set is dressed (R11).
const NATURAL_FLOOR_PREFIX: &str = "blends_natural_01";

/// What the caller knows about a square before erosion.
#[derive(Debug, Clone, Copy)]
pub struct SquareInput<'a> {
	pub x: i32,
	pub y: i32,
	/// Sprite names in list order; the first is the floor.
	pub objects: &'a [String],
	/// The square is outdoors and open to the sky (R11).
	pub exterior: bool,
	/// Some object of the square has the wall object type (R12).
	pub holds_wall: bool,
}

/// The numbers of the square from its position (R1, R5, R7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SquareNumbers {
	pub noise_value: i32,
	pub soil: u8,
	pub draw: u8,
}

/// The decision for a square: its record and what happens to the map objects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decision {
	pub record: Record,
	/// Indexes of map objects the erosion object replaces and removes from the list.
	pub removed: Vec<usize>,
	/// Index of a map object that stays in its place and becomes the erosion object (R35).
	pub in_place: Option<usize>,
}

/// R10, R11, R13: the decision for the square, or `None` when the rules leave it alone.
pub fn decide(
	tables: &SpecTables,
	square: &SquareInput<'_>,
	numbers: &SquareNumbers,
) -> Option<Decision> {
	if !takes_part(square) {
		return None;
	}
	redress::tree(tables, square, numbers)
		.or_else(|| new_growth::tree(tables, square, numbers))
		.or_else(|| redress::bush(tables, square, numbers))
		.or_else(|| new_growth::bush(tables, square, numbers))
		.or_else(|| redress::plant(square, numbers))
		.or_else(|| new_growth::plant(tables, square, numbers))
		.or_else(|| redress::grass(square))
}

/// R10, R11: a natural floor first, and the square is exterior.
fn takes_part(square: &SquareInput<'_>) -> bool {
	square.exterior
		&& square
			.objects
			.first()
			.is_some_and(|floor| floor.starts_with(NATURAL_FLOOR_PREFIX))
}

/// The decision for a record that is a new object at the end of the list, replacing the given map objects.
fn replacing(record: Record, removed: Vec<usize>) -> Decision {
	Decision {
		record,
		removed,
		in_place: None,
	}
}

/// The decision for a map object that stays and is renamed.
fn staying(record: Record, index: usize) -> Decision {
	Decision {
		record,
		removed: Vec::new(),
		in_place: Some(index),
	}
}

/// R23: the kind a draw picks from the soil class's list of the category.
fn kind_from_list(tables: &SpecTables, category: Category, numbers: &SquareNumbers) -> u8 {
	let list = tables.choice_list(category, numbers.soil);
	let slot = crate::position::pick(numbers.draw, list.len());
	list.get(slot).copied().unwrap_or(0)
}

/// The whole number after `prefix` in a sprite name that is exactly the prefix and digits.
fn number_after(name: &str, prefix: &str) -> Option<u32> {
	let digits = name.strip_prefix(prefix)?;
	if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
		return None;
	}
	digits.parse().ok()
}

#[cfg(test)]
mod tests;

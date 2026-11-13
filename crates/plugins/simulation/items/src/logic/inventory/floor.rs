//! Items that lie on the floor of a square: which items, and where inside the square each lies. The rules of what may be put there (the limit
//! of the floor, solid floor, reach) are the interface's (TR5) and the world's. Spec: sim/inventory-engine.md CE3, CE5, TR5; sim/player-inventory.md PN4, PN6.

use std::collections::HashMap;

use super::ids::ItemId;
use super::store::ItemStore;

/// PN4, PN6: an item dropped on a square lies at least this far from the square's edges.
const DROP_OFFSET_MIN: f64 = 0.1;
/// PN4, PN6: and at most this far (x and y are drawn uniformly between the two).
const DROP_OFFSET_MAX: f64 = 0.9;

/// A square of the world, by its coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FloorSquare {
	pub x: i32,
	pub y: i32,
	pub z: i32,
}

/// An item that lies on a square, and the place inside the square it was put at (each from 0 to 1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FloorItem {
	pub item: ItemId,
	pub x: f32,
	pub y: f32,
}

/// The floors of every square that has an item on it.
#[derive(Debug, Clone, Default)]
pub struct Floors {
	squares: HashMap<FloorSquare, Vec<FloorItem>>,
}

impl ItemStore {
	/// Puts the item on the floor of the square at a place drawn uniformly inside it (PN4, PN6). The item leaves the container that held it
	/// (the caller has dealt with hands and worn lists) and any other floor it lay on.
	pub fn place_on_floor(
		&mut self,
		square: FloorSquare,
		item: ItemId,
	) {
		self.remove_item(item);
		self.remove_from_floor(item);
		let place = FloorItem {
			item,
			x: self.draw_drop_offset(),
			y: self.draw_drop_offset(),
		};
		self.floors.squares.entry(square).or_default().push(place);
	}

	/// The items on the floor of a square, in the order they were put there.
	pub fn floor_items(
		&self,
		square: FloorSquare,
	) -> Vec<FloorItem> {
		self.floors.squares.get(&square).cloned().unwrap_or_default()
	}

	/// The square whose floor the item lies on.
	pub fn floor_square_of(
		&self,
		item: ItemId,
	) -> Option<FloorSquare> {
		self.floors
			.squares
			.iter()
			.find(|(_, items)| items.iter().any(|placed| placed.item == item))
			.map(|(&square, _)| square)
	}

	/// Takes the item off whatever floor it lies on. Returns whether it lay on one.
	pub fn remove_from_floor(
		&mut self,
		item: ItemId,
	) -> bool {
		let Some(square) = self.floor_square_of(item) else {
			return false;
		};
		let Some(items) = self.floors.squares.get_mut(&square) else {
			return false;
		};
		items.retain(|placed| placed.item != item);
		if items.is_empty() {
			self.floors.squares.remove(&square);
		}
		true
	}

	fn draw_drop_offset(&mut self) -> f32 {
		(DROP_OFFSET_MIN + (DROP_OFFSET_MAX - DROP_OFFSET_MIN) * self.floor_draws.unit_f64()) as f32
	}
}

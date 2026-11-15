//! Items that lie on the floor of a square, as world item objects: which item, where inside the square it lies, when it was dropped and the two flags the
//! removal rule and the placement cursor read. The rules of what may be put there (the limit of the floor, solid floor, reach) are the interface's (TR5)
//! and the world's. Spec: sim/inventory-engine.md CE3, CE5, TR5; sim/player-inventory.md PN4, PN6; sim/world-containers.md WC14 to WC17.

use std::collections::HashMap;

use super::bodies::DeadBody;
use super::ids::ItemId;
use super::store::ItemStore;

/// PN4, PN6: an item dropped on a square lies at least this far from the square's edges.
const DROP_OFFSET_MIN: f64 = 0.1;
/// PN4, PN6: and at most this far (x and y are drawn uniformly between the two).
const DROP_OFFSET_MAX: f64 = 0.9;
/// WC14: the drop time of an object made with none.
pub const NO_DROP_TIME: f64 = -1.0;
/// WC14: an offset of exactly zero is replaced by a draw of this many thousandths (0 to 999).
const ZERO_OFFSET_THOUSANDTHS: u64 = 1000;
/// WC14: an item with no turn of its own gets a whole number of degrees below this.
const FULL_TURN_DEGREES: u64 = 360;

/// A square of the world, by its coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FloorSquare {
	pub x: i32,
	pub y: i32,
	pub z: i32,
}

/// WC15: what an item becomes when it is put on a floor besides lying there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FloorSpecial {
	/// An item that lies there.
	#[default]
	Plain,
	/// A generator item: the square then has a generator.
	Generator,
	/// A corpse item (human or animal): the square then has a dead body.
	Corpse,
}

/// WC14: an item that lies on a square, and everything its world item object keeps.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FloorItem {
	pub item: ItemId,
	/// The place inside the square (x and y from 0 to 1) and the height in tiles.
	pub x: f32,
	pub y: f32,
	pub z: f32,
	/// The world age in hours when the object was made; [`NO_DROP_TIME`] for none.
	pub drop_time: f64,
	/// WC23: the sandbox removal rule leaves this item alone.
	pub ignore_removal: bool,
	/// The object was placed with the 3D placement cursor.
	pub extended_placement: bool,
	pub special: FloorSpecial,
}

/// How a new world item object is made: the place and the facts of the call.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FloorPlacement {
	pub x: f32,
	pub y: f32,
	pub z: f32,
	pub drop_time: f64,
	pub special: FloorSpecial,
}

impl FloorPlacement {
	/// A plain item put at a place, made at world age `drop_time`.
	pub fn at(
		x: f32,
		y: f32,
		z: f32,
		drop_time: f64,
	) -> FloorPlacement {
		FloorPlacement {
			x,
			y,
			z,
			drop_time,
			special: FloorSpecial::Plain,
		}
	}
}

/// The floors of every square that has an item on it.
#[derive(Debug, Clone, Default)]
pub struct Floors {
	squares: HashMap<FloorSquare, Vec<FloorItem>>,
	/// The dead bodies lying on squares, in the order they were made.
	pub(super) bodies: HashMap<FloorSquare, Vec<DeadBody>>,
	/// The number the next dead body gets.
	pub(super) next_body: u32,
}

impl ItemStore {
	/// Puts the item on the floor of the square at a place drawn uniformly inside it (PN4, PN6), made at world age `drop_time`. The item leaves the
	/// container that held it (the caller has dealt with hands and worn lists) and any other floor it lay on.
	pub fn place_on_floor(
		&mut self,
		square: FloorSquare,
		item: ItemId,
		drop_time: f64,
	) {
		let (x, y) = (self.draw_drop_offset(), self.draw_drop_offset());
		self.place_on_floor_with(square, item, FloorPlacement::at(x, y, 0.0, drop_time));
	}

	/// WC14, WC15: makes the world item object of an item at the place the caller chose (`AddWorldInventoryItem`). An offset of exactly zero in x or y is
	/// replaced by a draw of 0 to 0.999 in thousandths, and an item with no turn of its own gets a whole number of degrees from 0 to 359. The item leaves
	/// the container that held it and any other floor it lay on; the object goes last in the square's world object list (WC16).
	pub fn place_on_floor_with(
		&mut self,
		square: FloorSquare,
		item: ItemId,
		placement: FloorPlacement,
	) {
		self.remove_item(item);
		self.remove_from_floor(item);
		let (x, y) = (self.nonzero_offset(placement.x), self.nonzero_offset(placement.y));
		self.give_unset_turn(item);
		self.floors.squares.entry(square).or_default().push(FloorItem {
			item,
			x,
			y,
			z: placement.z,
			drop_time: placement.drop_time,
			ignore_removal: false,
			extended_placement: false,
			special: placement.special,
		});
	}

	/// The items on the floor of a square, in the order they were put there.
	pub fn floor_items(
		&self,
		square: FloorSquare,
	) -> Vec<FloorItem> {
		self.floors.squares.get(&square).cloned().unwrap_or_default()
	}

	/// Every square that has items on its floor, with them in the order they were put there. The order of the squares is not defined.
	pub fn floor_squares(&self) -> impl Iterator<Item = (FloorSquare, &[FloorItem])> {
		self.floors.squares.iter().map(|(&square, items)| (square, items.as_slice()))
	}

	/// The world item object of the item, when it lies on a floor.
	pub fn floor_object(
		&self,
		item: ItemId,
	) -> Option<&FloorItem> {
		self.floors.squares.values().flatten().find(|placed| placed.item == item)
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

	/// The world item object of a generator that lies on the square, when one does.
	pub fn generator_on(
		&self,
		square: FloorSquare,
	) -> Option<ItemId> {
		self.floors
			.squares
			.get(&square)?
			.iter()
			.find(|placed| placed.special == FloorSpecial::Generator)
			.map(|placed| placed.item)
	}

	/// WC23: sets whether the removal rule of the sandbox leaves the item alone. Nothing happens for an item that lies on no floor.
	pub fn set_ignore_removal(
		&mut self,
		item: ItemId,
		ignore: bool,
	) {
		if let Some(object) = self.floor_object_mut(item) {
			object.ignore_removal = ignore;
		}
	}

	/// Sets whether the item was placed with the 3D placement cursor. Nothing happens for an item that lies on no floor.
	pub fn set_extended_placement(
		&mut self,
		item: ItemId,
		extended: bool,
	) {
		if let Some(object) = self.floor_object_mut(item) {
			object.extended_placement = extended;
		}
	}

	fn floor_object_mut(
		&mut self,
		item: ItemId,
	) -> Option<&mut FloorItem> {
		self.floors.squares.values_mut().flatten().find(|placed| placed.item == item)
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

	/// WC14: an offset of exactly zero becomes a draw of 0 to 0.999 in thousandths, so a script that wants a corner passes a tiny number.
	fn nonzero_offset(
		&mut self,
		offset: f32,
	) -> f32 {
		if offset != 0.0 {
			return offset;
		}
		self.floor_draws.below(ZERO_OFFSET_THOUSANDTHS) as f32 / ZERO_OFFSET_THOUSANDTHS as f32
	}

	/// WC14: an item with no turn of its own gets a whole number of degrees from 0 to 359.
	fn give_unset_turn(
		&mut self,
		item: ItemId,
	) {
		if self.item(item).fields().world_z_rotation().is_some() {
			return;
		}
		let degrees = self.floor_draws.below(FULL_TURN_DEGREES) as i32;
		self.item_mut(item).fields_mut().set_world_z_rotation(degrees);
	}
}

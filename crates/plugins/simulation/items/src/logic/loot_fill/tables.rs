//! The loot distribution tables as the engine holds them (spec: sim/loot-decay.md, "Which list is rolled for a container"): per room kind a list for
//! each container kind, plain lists and sets of named lists, and the named lists themselves. The tables are data of the user's install; a reader
//! outside this crate fills these types from them.

use std::collections::HashMap;

/// One entry of a list: the item's name as the table writes it and its number.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemEntry {
	pub name: String,
	pub chance: f32,
}

/// The switches a list can carry; each one changes the state of what it spawns (loot-spawning LT10 to LT19) or how it is rolled.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ListFlags {
	/// The fill ends at the first item spawned (LT17).
	pub only_one: bool,
	/// Every item is pristine (LT19).
	pub shop: bool,
	/// Items are wrecked (LT13).
	pub trash: bool,
	/// Items are worn (LT14).
	pub worn: bool,
	/// Foods are rotten more often (LT15).
	pub rotten: bool,
	/// A cookable food may be burnt (LT16).
	pub can_burn: bool,
	/// A cookable food is cooked (LT16).
	pub cook_food: bool,
	/// A firearm comes with its spare ammunition in the way of a gun store (LT18).
	pub gun_storage: bool,
	/// A firearm brings no ammunition (LT18).
	pub no_ammunition: bool,
	/// The zombie density adds nothing to the chance of the list's items (L12).
	pub ignore_zombie_density: bool,
}

/// A list of items with its number of rolls, an optional junk list rolled first and its switches.
#[derive(Debug, Clone, PartialEq)]
pub struct PlainList {
	pub rolls: i32,
	pub items: Vec<ItemEntry>,
	pub junk: Option<Box<PlainList>>,
	pub flags: ListFlags,
	/// A corpse's list may switch the generic list of its sex off (L15).
	pub default_inventory_loot: bool,
}

impl PlainList {
	/// A list of `rolls` rolls over `items`, with no junk and no switch.
	pub fn new(
		rolls: i32,
		items: Vec<ItemEntry>,
	) -> PlainList {
		PlainList {
			rolls,
			items,
			junk: None,
			flags: ListFlags::default(),
			default_inventory_loot: true,
		}
	}
}

/// One named list of a procedural set, with the conditions that force it (L6).
#[derive(Debug, Clone, PartialEq)]
pub struct NamedChoice {
	pub name: String,
	pub min: i32,
	pub max: i32,
	/// The weight of the list in the pick; 0 or less counts as 1 (L8).
	pub weight: i32,
	/// Tile names: the list is forced when the container's own square holds one.
	pub tiles: Vec<String>,
	/// Room names: the list is forced when the container's building holds such a room.
	pub rooms: Vec<String>,
	/// Zone types or names: the list is forced when the square lies in such a zone.
	pub zones: Vec<String>,
	/// Tile names: the list is forced when another square of the container's room holds one.
	pub items: Vec<String>,
}

impl NamedChoice {
	/// A list with no condition, weight 1, that may be used any number of times.
	pub fn plain(
		name: &str,
		min: i32,
		max: i32,
		weight: i32,
	) -> NamedChoice {
		NamedChoice {
			name: name.to_owned(),
			min,
			max,
			weight,
			tiles: Vec::new(),
			rooms: Vec::new(),
			zones: Vec::new(),
			items: Vec::new(),
		}
	}

	/// Whether the list has any condition; such a list is a candidate only when a condition holds (L6).
	pub fn has_condition(&self) -> bool {
		!(self.tiles.is_empty()
			&& self.rooms.is_empty()
			&& self.zones.is_empty()
			&& self.items.is_empty())
	}

	/// The weight the pick uses (L8).
	pub fn pick_weight(&self) -> i32 {
		self.weight.max(1)
	}
}

/// What a container kind of a room is given: one list, or a set of named lists out of which one is chosen.
#[derive(Debug, Clone, PartialEq)]
pub enum ContainerList {
	Plain(PlainList),
	Procedural(Vec<NamedChoice>),
}

/// The lists of one room kind by container kind (`all` and `other` are container kinds of their own).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RoomTable {
	pub containers: HashMap<String, ContainerList>,
}

/// Every table the item picker reads.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LootTables {
	/// The room kinds, with the generic table under `all`.
	pub rooms: HashMap<String, RoomTable>,
	/// The named lists procedural sets point to.
	pub named: HashMap<String, PlainList>,
	/// The lists at the top level of the table, by item type (a bag's own contents, L18).
	pub tops: HashMap<String, PlainList>,
}

/// The room kind of the generic table.
pub const GENERIC_ROOM: &str = "all";
/// The container kind of a room's list for every container.
pub const ALL_CONTAINERS: &str = "all";
/// The container kind of a room's list for the containers it names no list for.
pub const OTHER_CONTAINERS: &str = "other";

impl LootTables {
	/// The generic table.
	pub fn generic(&self) -> Option<&RoomTable> {
		self.rooms.get(GENERIC_ROOM)
	}

	/// The list of a bag item's own contents, by item type without module (L18).
	pub fn top_list(
		&self,
		item_type: &str,
	) -> Option<&PlainList> {
		self.tops.get(item_type)
	}
}

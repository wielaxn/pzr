//! What one tile says about walking over the square it is on, read from its definition once.
//!
//! [`SpriteFacts`](super::SpriteFacts) answers the sight questions; these are the facts a path finder needs: which kind of
//! piece the tile puts on the north or west edge of its square, whether it fills the square, whether it is a bush, and
//! which part of a stairs it is. They are worked out from the tile's flags and properties by name (spec
//! `spec/data/tile-definitions.md` P4 and P5, and `spec/sim/navigation.md` N12, N13), once per sprite, and kept by the
//! tile catalog next to the sight facts. The object kind (door, window, window frame) is not a tile fact; the reader
//! combines both (`pz-nav`'s world view).

use pz_data_tiles::Sprite;

/// A low fence or low wall on an edge that a character can hop (flag `HoppableN` or `HoppableW`).
const NORTH_LOW_FENCE_FLAG: &str = "HoppableN";
const WEST_LOW_FENCE_FLAG: &str = "HoppableW";
/// A tall fence on an edge (flag `TallHoppableN` or `TallHoppableW`).
const NORTH_TALL_FENCE_FLAG: &str = "TallHoppableN";
const WEST_TALL_FENCE_FLAG: &str = "TallHoppableW";
/// The edge collides (flag `collideN` or `collideW`).
const NORTH_COLLIDE_FLAG: &str = "collideN";
const WEST_COLLIDE_FLAG: &str = "collideW";
/// The tile is a door leaf on the edge (flag `doorN` or `doorW`).
const NORTH_DOOR_FLAG: &str = "doorN";
const WEST_DOOR_FLAG: &str = "doorW";
/// The tile carries a window on the edge (flag or property `WindowN` or `WindowW`, tile definitions P4).
const NORTH_WINDOW_NAME: &str = "WindowN";
const WEST_WINDOW_NAME: &str = "WindowW";
/// The tile is the wall with a gap for a door on the edge (properties `DoorWallN`, `DoorWallNTrans` and the west pair).
const NORTH_DOOR_GAP_PROPERTIES: [&str; 2] = ["DoorWallN", "DoorWallNTrans"];
const WEST_DOOR_GAP_PROPERTIES: [&str; 2] = ["DoorWallW", "DoorWallWTrans"];
/// A tile that fills its square for walkers: the flag `solid`, or `solidtrans` (furniture a walker cannot cross but can see over).
const SOLID_FLAG: &str = "solid";
const SOLID_TRANS_FLAG: &str = "solidtrans";
/// Bushes and hedges: the flags `vegitation` (spelt so in the definitions) and `canBeCut` together. Grass and the pictures of erosion's
/// ground cover carry the first without the second.
const VEGETATION_FLAG: &str = "vegitation";
const CUTTABLE_FLAG: &str = "canBeCut";
/// Furniture made for outdoors has a snow overlay (property `SnowTile`).
const SNOW_TILE_PROPERTY: &str = "SnowTile";
/// A tile that is a piece of furniture the player can pick up (property `IsMoveAble`).
const MOVEABLE_PROPERTY: &str = "IsMoveAble";
/// The tile is a leaf of a garage door (property `GarageDoor`, spec doors-windows D2).
const GARAGE_DOOR_PROPERTY: &str = "GarageDoor";

/// Which part of a stairs a tile is, from its object type `stairsTW` to `stairsBN` (tile definitions: object types).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StairsPart {
	/// The upper end: one flat step from here reaches the landing one level up.
	Top,
	/// A step in the middle of the run.
	Middle,
	/// The lower end, where the stairs are entered.
	Bottom,
}

/// The way a stairs climbs: towards the west or towards the north.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StairsFacing {
	/// Climbing towards smaller x.
	West,
	/// Climbing towards smaller y.
	North,
}

/// The stairs tile on a square.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StairsTile {
	/// Which part of the run the square is.
	pub part: StairsPart,
	/// The way up.
	pub facing: StairsFacing,
}

/// The object types of the six stairs tiles.
const STAIRS_TYPES: [(&str, StairsTile); 6] = [
	("stairsTW", stairs_tile(StairsPart::Top, StairsFacing::West)),
	(
		"stairsMW",
		stairs_tile(StairsPart::Middle, StairsFacing::West),
	),
	(
		"stairsBW",
		stairs_tile(StairsPart::Bottom, StairsFacing::West),
	),
	(
		"stairsTN",
		stairs_tile(StairsPart::Top, StairsFacing::North),
	),
	(
		"stairsMN",
		stairs_tile(StairsPart::Middle, StairsFacing::North),
	),
	(
		"stairsBN",
		stairs_tile(StairsPart::Bottom, StairsFacing::North),
	),
];

const fn stairs_tile(part: StairsPart, facing: StairsFacing) -> StairsTile {
	StairsTile { part, facing }
}

/// What a tile puts on one edge of its square.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EdgeWalk {
	/// The edge collides: nobody walks across it.
	pub collides: bool,
	/// A low fence or wall that can be hopped.
	pub low_fence: bool,
	/// A tall fence.
	pub tall_fence: bool,
	/// A door leaf.
	pub door: bool,
	/// A window (a window object, or the wall hole it sits in).
	pub window: bool,
	/// The wall with a gap for a door.
	pub door_gap: bool,
}

/// The walking facts of one tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct WalkFacts {
	/// What the tile puts on the north edge of its square.
	pub north: EdgeWalk,
	/// What the tile puts on the west edge of its square.
	pub west: EdgeWalk,
	/// The tile fills the square (flag `solid`).
	pub solid: bool,
	/// The tile is furniture that fills the square but can be seen over (flag `solidtrans`).
	pub solid_trans: bool,
	/// The tile is a bush or a hedge.
	pub bush: bool,
	/// The tile is made for outdoors (it has a snow overlay): park benches, public bins, fences.
	pub outdoor: bool,
	/// The tile is a piece of furniture the player can pick up (property `IsMoveAble`).
	pub moveable: bool,
	/// The tile is a leaf of a garage door.
	pub garage_door: bool,
	/// The stairs part the tile is, if it is one.
	pub stairs: Option<StairsTile>,
}

impl WalkFacts {
	/// Reads the facts out of a tile definition.
	pub fn of_sprite(sprite: &Sprite) -> WalkFacts {
		let edge = |names: &EdgeNames| EdgeWalk {
			collides: sprite.has_flag(names.collide),
			low_fence: sprite.has_flag(names.low_fence),
			tall_fence: sprite.has_flag(names.tall_fence),
			door: sprite.has_flag(names.door),
			window: sprite.has_flag(names.window) || sprite.property(names.window).is_some(),
			door_gap: names
				.door_gap
				.iter()
				.any(|key| sprite.property(key).is_some()),
		};
		WalkFacts {
			north: edge(&NORTH_NAMES),
			west: edge(&WEST_NAMES),
			solid: sprite.has_flag(SOLID_FLAG),
			solid_trans: sprite.has_flag(SOLID_TRANS_FLAG),
			bush: sprite.has_flag(VEGETATION_FLAG) && sprite.has_flag(CUTTABLE_FLAG),
			outdoor: sprite.property(SNOW_TILE_PROPERTY).is_some(),
			moveable: sprite.property(MOVEABLE_PROPERTY).is_some(),
			garage_door: sprite.property(GARAGE_DOOR_PROPERTY).is_some(),
			stairs: stairs_of(sprite),
		}
	}
}

struct EdgeNames {
	collide: &'static str,
	low_fence: &'static str,
	tall_fence: &'static str,
	door: &'static str,
	window: &'static str,
	door_gap: &'static [&'static str],
}

const NORTH_NAMES: EdgeNames = EdgeNames {
	collide: NORTH_COLLIDE_FLAG,
	low_fence: NORTH_LOW_FENCE_FLAG,
	tall_fence: NORTH_TALL_FENCE_FLAG,
	door: NORTH_DOOR_FLAG,
	window: NORTH_WINDOW_NAME,
	door_gap: &NORTH_DOOR_GAP_PROPERTIES,
};

const WEST_NAMES: EdgeNames = EdgeNames {
	collide: WEST_COLLIDE_FLAG,
	low_fence: WEST_LOW_FENCE_FLAG,
	tall_fence: WEST_TALL_FENCE_FLAG,
	door: WEST_DOOR_FLAG,
	window: WEST_WINDOW_NAME,
	door_gap: &WEST_DOOR_GAP_PROPERTIES,
};

/// The stairs tile a definition's object type names, if any.
fn stairs_of(sprite: &Sprite) -> Option<StairsTile> {
	let type_name = sprite
		.object_type
		.and_then(|index| pz_data_tiles::OBJECT_TYPES.get(index))?;
	STAIRS_TYPES
		.iter()
		.find(|(name, _)| name == type_name)
		.map(|(_, tile)| *tile)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn tile(flags: &[&str], properties: &[&str], object_type: Option<&str>) -> Sprite {
		let mut sprite = Sprite::for_tile("test_tile_0", 1);
		for flag in flags {
			sprite.set_flag(flag);
		}
		for property in properties {
			sprite
				.properties
				.insert((*property).to_owned(), String::new());
		}
		sprite.object_type = object_type.and_then(pz_data_tiles::object_type_index);
		sprite
	}

	#[test]
	fn a_low_fence_hops_on_its_own_edge_only() {
		let fence = WalkFacts::of_sprite(&tile(&["collideN", "HoppableN"], &[], Some("wall")));
		assert!(fence.north.collides && fence.north.low_fence && !fence.north.tall_fence);
		assert_eq!(fence.west, EdgeWalk::default());
	}

	#[test]
	fn a_tall_fence_is_not_a_low_one() {
		let fence = WalkFacts::of_sprite(&tile(&["collideW", "TallHoppableW"], &[], None));
		assert!(fence.west.tall_fence && !fence.west.low_fence);
	}

	#[test]
	fn the_window_name_counts_as_flag_or_property() {
		let as_flag = WalkFacts::of_sprite(&tile(&["WindowN"], &[], None));
		let as_property = WalkFacts::of_sprite(&tile(&[], &["WindowW"], None));
		assert!(as_flag.north.window && !as_flag.west.window);
		assert!(as_property.west.window);
	}

	#[test]
	fn a_wall_with_a_gap_for_a_door_is_a_door_gap_not_a_collision() {
		let gap = WalkFacts::of_sprite(&tile(&["cutW"], &["DoorWallW"], None));
		assert!(gap.west.door_gap && !gap.west.collides);
	}

	#[test]
	fn furniture_vegetation_and_stairs_are_read_from_flags_and_object_type() {
		let table = WalkFacts::of_sprite(&tile(&["solidtrans"], &["IsMoveAble"], None));
		assert!(table.solid_trans && table.moveable && !table.solid);
		let hedge = WalkFacts::of_sprite(&tile(&["vegitation", "canBeCut"], &[], None));
		assert!(hedge.bush);
		let grass = WalkFacts::of_sprite(&tile(&["vegitation", "canBeRemoved"], &[], None));
		assert!(!grass.bush);
		let bench = WalkFacts::of_sprite(&tile(&["solidtrans"], &["SnowTile"], None));
		assert!(bench.solid_trans && bench.outdoor);
		let garage = WalkFacts::of_sprite(&tile(&["doorN"], &["GarageDoor"], None));
		assert!(garage.garage_door && garage.north.door);
		let step = WalkFacts::of_sprite(&tile(&[], &[], Some("stairsMN")));
		assert_eq!(
			step.stairs,
			Some(stairs_tile(StairsPart::Middle, StairsFacing::North))
		);
		assert_eq!(
			WalkFacts::of_sprite(&tile(&[], &[], None)),
			WalkFacts::default()
		);
	}
}

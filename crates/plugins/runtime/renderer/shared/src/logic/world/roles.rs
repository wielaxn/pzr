//! What an object is to the cut-away rules (spec `spec/render/cutaway.md` C9 to C13): a wall piece, a door, a window, a floor or any
//! other object.

use pz_data_tiles::{Sprite, object_type_index};
use pz_world::ObjectKind;

/// The side of a square a wall, door or window stands on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
	North,
	West,
}

/// The hole a wall piece has in it (cutaway.md C17): the mask rows of a cut piece depend on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opening {
	Window,
	DoubleWindowLeft,
	DoubleWindowRight,
	Door,
	DoubleDoorLeft,
	DoubleDoorRight,
	/// A garage door: the piece is the door itself (it has no door object beside it). A door is three pieces wide; the tile says which one this is.
	GarageDoorLeft,
	GarageDoorMiddle,
	GarageDoorRight,
}

impl Opening {
	/// Whether the hole is a window's (its outline fades with the window, C18) and not a door's.
	pub fn is_window(self) -> bool {
		matches!(self, Opening::Window | Opening::DoubleWindowLeft | Opening::DoubleWindowRight)
	}

	/// Whether the hole is a garage door's.
	pub fn is_garage_door(self) -> bool {
		matches!(
			self,
			Opening::GarageDoorLeft | Opening::GarageDoorMiddle | Opening::GarageDoorRight
		)
	}
}

/// The part an object plays when walls are cut.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObjectRole {
	/// A wall piece (or a window or door frame attached to one): cut down to a band through a mask. `north` and `west` say which of its
	/// two walls it holds; a corner piece holds both.
	Wall {
		north: bool,
		west: bool,
		/// The piece is drawn whole even on a cut square (an interior transparent wall).
		drawn_whole: bool,
		/// The piece has a window or a door in it (`WindowN`, `DoorWallN` and the others, C17).
		opening: Option<Opening>,
	},
	/// A door or door frame: see-through on a cut square.
	Door(Edge),
	/// The open picture of a garage door's leaf: no wall piece, but the square is wall-like and is cut with its row (cutaway.md Terms, C8 d); on a cut square
	/// it is a ghost like a cut door, with the outline of its doorway over it while the player could see through it.
	OpenGarageDoor {
		edge: Edge,
		opening: Opening,
	},
	/// A window or window frame: see-through by distance on a cut square.
	Window(Edge),
	/// A curtain: it follows the window it hangs over, on its own square or the one beside it (C23).
	Curtain {
		/// The wall edge of the window.
		edge: Edge,
		/// The window's square, as an offset from the curtain's square: (0, 0), or (1, 0) for a curtain on the east side, (0, 1) on the south.
		window_square: (i32, i32),
	},
	/// The south-east corner post of a wall: cut for both walls.
	CornerPost,
	/// The ground and what lies flat on it: never faded.
	Floor,
	/// Everything else: furniture, curtains, plants, fixtures.
	Other,
}

const NORTH_WALL_PROPERTIES: [&str; 6] =
	["WallN", "WallNTrans", "DoorWallN", "DoorWallNTrans", "WallNW", "WallNWTrans"];
const WEST_WALL_PROPERTIES: [&str; 6] =
	["WallW", "WallWTrans", "DoorWallW", "DoorWallWTrans", "WallNW", "WallNWTrans"];
const DOOR_WALL_PROPERTIES: [&str; 4] =
	["DoorWallN", "DoorWallNTrans", "DoorWallW", "DoorWallWTrans"];
const WINDOW_HOLE_PROPERTIES: [&str; 2] = ["WindowN", "WindowW"];
/// The tile property that names the cut shape of a double window or door (cutaway.md C17).
const CUTAWAY_HINT_PROPERTY: &str = "CutawayHint";
/// The tile property of a garage door piece (every leaf of every garage door has it).
const GARAGE_DOOR_PROPERTY: &str = "GarageDoor";
/// The tile flag of the picture of an open door.
const OPEN_DOOR_FLAG: &str = "open";
const RUG_SHEET_PREFIX: &str = "floors_rugs_";
const TRANSPARENT_WALL_PROPERTIES: [&str; 3] = ["WallNTrans", "WallWTrans", "WallNWTrans"];
const DOOR_SHEET_PREFIX: &str = "fixtures_doors_";
const WINDOW_SHEET_PREFIX: &str = "fixtures_windows_";

fn has_any(
	sprite: &Sprite,
	keys: &[&str],
) -> bool {
	keys.iter().any(|key| sprite.property(key).is_some())
}

/// The tile types of the roof pieces that overhang and fade beside a collapsed building (cutout-audit.md CO-L5).
const ROOF_OVERHANG_TYPES: [&str; 3] = ["WestRoofB", "WestRoofM", "WestRoofT"];

/// Whether the tile of a picture is one of the roof pieces that fade beside a collapsed building: its object type is `WestRoofB`,
/// `WestRoofM` or `WestRoofT`, whatever sheet it comes from.
pub fn is_roof_overhang_sprite(sprite: &Sprite) -> bool {
	sprite.object_type.is_some()
		&& ROOF_OVERHANG_TYPES.iter().any(|name| sprite.object_type == object_type_index(name))
}

/// The role of an object made from a sprite.
pub fn role_of(
	kind: Option<ObjectKind>,
	name: &str,
	sprite: &Sprite,
) -> ObjectRole {
	if is_lying_on_the_floor(name, sprite) {
		return ObjectRole::Floor;
	}
	if sprite.has_flag("WallSE") {
		return ObjectRole::CornerPost;
	}
	if let Some(piece) = wall_piece_role(sprite) {
		return piece;
	}
	if matches!(kind, Some(ObjectKind::Door)) && is_open_garage_leaf(sprite) {
		return ObjectRole::OpenGarageDoor {
			edge: edge_of(sprite, true),
			opening: garage_opening_of(sprite),
		};
	}
	if matches!(kind, Some(ObjectKind::Door)) || name.starts_with(DOOR_SHEET_PREFIX) {
		return ObjectRole::Door(edge_of(sprite, true));
	}
	if let Some(curtain) = curtain_role(sprite) {
		return curtain;
	}
	let is_window = matches!(kind, Some(ObjectKind::Window | ObjectKind::WindowFrame));
	if is_window || name.starts_with(WINDOW_SHEET_PREFIX) {
		return ObjectRole::Window(edge_of(sprite, false));
	}
	ObjectRole::Other
}

/// The ground and what lies flat on it. A rug lies on the floor but fades like furniture (cutaway.md C22).
fn is_lying_on_the_floor(
	name: &str,
	sprite: &Sprite,
) -> bool {
	!name.starts_with(RUG_SHEET_PREFIX)
		&& (sprite.has_flag("solidfloor")
			|| sprite.has_flag("FloorOverlay")
			|| sprite.has_flag("attachedFloor"))
}

/// A wall piece: a tile with a north or west wall property, or the hole of a window (cutaway.md Terms). A double door frame is one too (C19).
fn wall_piece_role(sprite: &Sprite) -> Option<ObjectRole> {
	let is_wall_tile = sprite.object_type == object_type_index("wall");
	let window_hole = is_wall_tile && has_any(sprite, &WINDOW_HOLE_PROPERTIES);
	let north = has_any(sprite, &NORTH_WALL_PROPERTIES)
		|| (window_hole && sprite.property("WindowN").is_some());
	let west = has_any(sprite, &WEST_WALL_PROPERTIES)
		|| (window_hole && sprite.property("WindowW").is_some());
	if !(north || west) {
		return None;
	}
	let transparent = has_any(sprite, &TRANSPARENT_WALL_PROPERTIES);
	Some(ObjectRole::Wall {
		north,
		west,
		drawn_whole: transparent && !sprite.has_flag("exterior") && !window_hole,
		opening: opening_of(sprite, window_hole),
	})
}

/// The hole a wall piece has in it, with the cut shape its hint names.
fn opening_of(
	sprite: &Sprite,
	window_hole: bool,
) -> Option<Opening> {
	let hint = sprite.property(CUTAWAY_HINT_PROPERTY);
	if window_hole {
		return Some(match hint {
			Some("DoubleWindowLeft") => Opening::DoubleWindowLeft,
			Some("DoubleWindowRight") => Opening::DoubleWindowRight,
			_ => Opening::Window,
		});
	}
	if sprite.property(GARAGE_DOOR_PROPERTY).is_some() {
		return Some(garage_opening_of(sprite));
	}
	if !has_any(sprite, &DOOR_WALL_PROPERTIES) {
		return None;
	}
	Some(match hint {
		Some("DoubleDoorLeft") => Opening::DoubleDoorLeft,
		Some("DoubleDoorRight") => Opening::DoubleDoorRight,
		_ => Opening::Door,
	})
}

/// Which piece of its door a garage door's leaf is, by the cut shape its hint names.
fn garage_opening_of(sprite: &Sprite) -> Opening {
	match sprite.property(CUTAWAY_HINT_PROPERTY) {
		Some("GarageDoorMiddle") => Opening::GarageDoorMiddle,
		Some("GarageDoorRight") => Opening::GarageDoorRight,
		_ => Opening::GarageDoorLeft,
	}
}

/// Whether the picture is the open one of a garage door's leaf (a shut leaf is a wall piece).
fn is_open_garage_leaf(sprite: &Sprite) -> bool {
	sprite.property(GARAGE_DOOR_PROPERTY).is_some() && sprite.has_flag(OPEN_DOOR_FLAG)
}

/// A curtain (tile types `curtainN`, `curtainW`, `curtainE`, `curtainS`) hangs over a window on its wall edge; on the east and south sides
/// the window is on the next square.
fn curtain_role(sprite: &Sprite) -> Option<ObjectRole> {
	let is_type = |name: &str| {
		object_type_index(name).is_some() && sprite.object_type == object_type_index(name)
	};
	if is_type("curtainN") {
		return Some(ObjectRole::Curtain {
			edge: Edge::North,
			window_square: (0, 0),
		});
	}
	if is_type("curtainW") {
		return Some(ObjectRole::Curtain {
			edge: Edge::West,
			window_square: (0, 0),
		});
	}
	if is_type("curtainS") {
		return Some(ObjectRole::Curtain {
			edge: Edge::North,
			window_square: (0, 1),
		});
	}
	if is_type("curtainE") {
		return Some(ObjectRole::Curtain {
			edge: Edge::West,
			window_square: (1, 0),
		});
	}
	None
}

/// The edge of a door or window: the west one when its sprite says so.
fn edge_of(
	sprite: &Sprite,
	door: bool,
) -> Edge {
	let west_flags: [&str; 3] = if door {
		["doorW", "doorFrW", "WindowW"]
	} else {
		["windowW", "WindowW", "doorW"]
	};
	let west_type = ["doorFrW", "windowFW", "doorW"]
		.iter()
		.filter_map(|name| object_type_index(name))
		.any(|index| sprite.object_type == Some(index));
	let west_marked =
		west_flags.iter().any(|key| sprite.has_flag(key) || sprite.property(key).is_some());
	if west_type || west_marked {
		Edge::West
	} else {
		Edge::North
	}
}

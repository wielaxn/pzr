//! The objects that sit on an edge between two squares and change what passes it: doors, windows, curtains, barricades and
//! the player-built doors and windows (spec `spec/render/vision.md` V2, V10, V11, V23).
//!
//! [`SightSquare::of_square`] reads a square of the world once into the form the line rules use; [`EdgeObject::effect`] says
//! what one object does to one step. Door, window and curtain state is the world's `object_state`: for an untouched object it comes
//! from the picture (the tile flag `open` of an open door, the property `IsClosedState` of a drawn curtain, V10), for one the game has
//! changed from what the world keeps. A barricade that stops sight (3 planks or a sheet, doors-windows D1b and W1) is a second edge
//! object on its door's or window's edge.

use pz_world::{ObjectKind, ObjectRef, ObjectState, SquareFlags, SquarePos, SquareRef, WorldView};
use sprite_names::*;

use crate::logic::step::LineResult;

/// Tile flag and property names the rules read from a sprite's definition (spec V10, V23).
mod sprite_names {
	pub const DOOR_NORTH_FLAG: &str = "doorN";
	pub const DOOR_WEST_FLAG: &str = "doorW";
	pub const WINDOW_NORTH_FLAG: &str = "windowN";
	pub const NO_START_FLAG: &str = "noStart";
	/// A door-wall piece is a wall with a door opening, not a door (V11).
	pub const DOOR_WALL_PROPERTIES: [&str; 2] = ["DoorWallN", "DoorWallW"];
	/// A glass door lets sight through in either state (V23).
	pub const GLASS_DOOR_PROPERTY: &str = "doorTrans";
	/// A window sprite that is a wall piece is handled as a wall (the tile definition made it a wall, V12 model).
	pub const WALL_PIECE_PROPERTIES: [&str; 6] =
		["WallN", "WallW", "WallNW", "WallNTrans", "WallWTrans", "WallNWTrans"];
	/// The wall a curtain hangs on: north and west curtains hang on the near edge, south and east on the far edge.
	pub const CURTAIN_SIDE_FLAGS: [(&str, bool, bool); 4] = [
		("attachedN", true, false),
		("attachedS", true, true),
		("attachedW", false, false),
		("attachedE", false, true),
	];
}

/// What kind of edge object it is and its state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeObjectKind {
	/// A door of the map. A closed wooden or garage door blocks; an open one and a glass door (`glass`) let sight through (V23).
	Door {
		open: bool,
		glass: bool,
	},
	/// A window in any state lets sight through (V10).
	Window,
	/// A curtain blocks while closed, also over a glass door or a window (V23).
	Curtain {
		closed: bool,
		far_side: bool,
	},
	/// A barricade on a window or door blocks (V2).
	Barricade,
	/// A player-built door blocks unless open (V2).
	ThumpableDoor {
		open: bool,
	},
	/// A player-built window blocks (V2).
	ThumpableWindow,
}

/// One edge object: what it is and whether it stands on the north edge of its square (otherwise the west edge).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EdgeObject {
	pub kind: EdgeObjectKind,
	pub north: bool,
}

/// What one edge object does to one step between neighbouring squares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeEffect {
	/// The step does not cross the object's edge.
	None,
	/// The step crosses the edge and sight goes through; the result says how.
	LetsThrough(LineResult),
	/// The step crosses the edge and sight stops, unless the caller ignores doors and this object is a door.
	Blocks {
		is_door: bool,
	},
}

impl EdgeObject {
	/// The effect on the step from `from` to `to`. `owner_is_from` says whether the object stands on the square the step
	/// leaves (otherwise on the square it enters).
	pub fn effect(
		&self,
		owner_is_from: bool,
		from: SquarePos,
		to: SquarePos,
	) -> EdgeEffect {
		if from.z != to.z {
			return EdgeEffect::None;
		}
		match self.kind {
			EdgeObjectKind::Door {
				open,
				glass,
			} => {
				// An open door is treated as standing on the other axis (V2).
				let north = self.north != open;
				door_effect(crosses_edge(north, owner_is_from, from, to), open, open || glass)
			}
			EdgeObjectKind::ThumpableDoor {
				open,
			} => door_effect(crosses_edge(self.north != open, owner_is_from, from, to), open, open),
			EdgeObjectKind::Window => {
				if crosses_edge(self.north, owner_is_from, from, to) {
					EdgeEffect::LetsThrough(LineResult::ClearThroughWindow)
				} else {
					EdgeEffect::None
				}
			}
			EdgeObjectKind::Curtain {
				closed,
				far_side,
			} => {
				let on_low_edge = owner_is_from != far_side;
				if closed && crosses_edge(self.north, on_low_edge, from, to) {
					EdgeEffect::Blocks {
						is_door: false,
					}
				} else {
					EdgeEffect::None
				}
			}
			EdgeObjectKind::Barricade | EdgeObjectKind::ThumpableWindow => {
				if crosses_edge(self.north, owner_is_from, from, to) {
					EdgeEffect::Blocks {
						is_door: false,
					}
				} else {
					EdgeEffect::None
				}
			}
		}
	}
}

/// The effect of a door-like object whose edge the step does or does not cross.
fn door_effect(
	crossed: bool,
	open: bool,
	lets_through: bool,
) -> EdgeEffect {
	match (crossed, lets_through) {
		(false, _) => EdgeEffect::None,
		(true, true) if open => EdgeEffect::LetsThrough(LineResult::ClearThroughOpenDoor),
		(true, true) => EdgeEffect::LetsThrough(LineResult::ClearThroughClosedDoor),
		(true, false) => EdgeEffect::Blocks {
			is_door: true,
		},
	}
}

/// Whether a step from `from` to `to` crosses the edge of an object standing on the north (west) edge of the square it
/// belongs to. An object on the square the step leaves is crossed by a step towards north (west); an object on the square the
/// step enters is crossed by a step coming from the south (east) side.
fn crosses_edge(
	north: bool,
	owner_is_from: bool,
	from: SquarePos,
	to: SquarePos,
) -> bool {
	match (north, owner_is_from) {
		(true, true) => to.y < from.y,
		(false, true) => to.x < from.x,
		(true, false) => to.y > from.y,
		(false, false) => to.x > from.x,
	}
}

/// A square as the line rules read it: its facts and its edge objects, in the order of the square's special list.
#[derive(Debug, Clone, PartialEq)]
pub struct SightSquare {
	pub pos: SquarePos,
	pub flags: SquareFlags,
	/// Some object of the square has the tile flag `noStart` (V1, level steps).
	pub no_start: bool,
	pub objects: Vec<EdgeObject>,
}

impl SightSquare {
	/// Reads a square of a world.
	pub fn of_square(
		world: &dyn WorldView,
		square: SquareRef<'_>,
	) -> SightSquare {
		let no_start = square.objects().any(|object| {
			world
				.tiles()
				.sprite(object.sprite())
				.is_some_and(|sprite| sprite.has_flag(NO_START_FLAG))
		});
		SightSquare {
			pos: square.pos(),
			flags: square.flags(),
			no_start,
			objects: edge_objects_of_square(world, square),
		}
	}

	/// A square made of plain facts and objects, for tests of the rules.
	pub fn new(
		pos: SquarePos,
		flags: SquareFlags,
		objects: Vec<EdgeObject>,
	) -> SightSquare {
		SightSquare {
			pos,
			flags,
			no_start: false,
			objects,
		}
	}
}

fn edge_objects_of_square(
	world: &dyn WorldView,
	square: SquareRef<'_>,
) -> Vec<EdgeObject> {
	let mut objects = Vec::new();
	for object in square.special_objects() {
		edge_objects_of(world, object, &mut objects);
	}
	objects
}

/// The edge objects an object of the world makes: none for most objects, one for a door, window or curtain, and a second, the barricade,
/// for a door or window whose barricade stops sight (spec doors-windows D1b, W1).
fn edge_objects_of(
	world: &dyn WorldView,
	object: ObjectRef<'_>,
	out: &mut Vec<EdgeObject>,
) {
	let Some(sprite) = world.tiles().sprite(object.sprite()) else {
		return;
	};
	let state = world.object_state(object);
	match (object.kind(), state) {
		(ObjectKind::Door, ObjectState::Door(door)) => {
			if DOOR_WALL_PROPERTIES.iter().any(|key| sprite.property(key).is_some()) {
				return;
			}
			let north = sprite.has_flag(DOOR_NORTH_FLAG);
			if !north && !sprite.has_flag(DOOR_WEST_FLAG) {
				return;
			}
			out.push(EdgeObject {
				kind: EdgeObjectKind::Door {
					open: door.open,
					glass: sprite.property(GLASS_DOOR_PROPERTY).is_some(),
				},
				north,
			});
			if door.barricade_blocks_sight() {
				out.push(barricade_on(north));
			}
		}
		(ObjectKind::Window, ObjectState::Window(window)) => {
			if WALL_PIECE_PROPERTIES.iter().any(|key| sprite.property(key).is_some()) {
				return;
			}
			let north = sprite.has_flag(WINDOW_NORTH_FLAG);
			out.push(EdgeObject {
				kind: EdgeObjectKind::Window,
				north,
			});
			if window.barricade_blocks_sight() {
				out.push(barricade_on(north));
			}
		}
		(
			ObjectKind::Curtain,
			ObjectState::Curtain {
				open,
			},
		) => {
			let Some((_, north, far_side)) =
				CURTAIN_SIDE_FLAGS.iter().find(|(flag, _, _)| sprite.has_flag(flag))
			else {
				return;
			};
			out.push(EdgeObject {
				kind: EdgeObjectKind::Curtain {
					closed: !open,
					far_side: *far_side,
				},
				north: *north,
			});
		}
		_ => {}
	}
}

/// A barricade across the edge a door or window stands on.
fn barricade_on(north: bool) -> EdgeObject {
	EdgeObject {
		kind: EdgeObjectKind::Barricade,
		north,
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	const HERE: SquarePos = SquarePos {
		x: 5,
		y: 5,
		z: 0,
	};

	fn step_to(
		dx: i32,
		dy: i32,
	) -> SquarePos {
		SquarePos::new(HERE.x + dx, HERE.y + dy, 0)
	}

	fn door(
		open: bool,
		glass: bool,
		north: bool,
	) -> EdgeObject {
		EdgeObject {
			kind: EdgeObjectKind::Door {
				open,
				glass,
			},
			north,
		}
	}

	#[test]
	fn v11_a_closed_door_blocks_the_edge_it_stands_on_and_not_the_others() {
		let north_door = door(false, false, true);
		let blocks = EdgeEffect::Blocks {
			is_door: true,
		};
		assert_eq!(north_door.effect(true, HERE, step_to(0, -1)), blocks);
		assert_eq!(north_door.effect(true, HERE, step_to(-1, 0)), EdgeEffect::None);
		assert_eq!(north_door.effect(true, HERE, step_to(0, 1)), EdgeEffect::None);
		// Held by the square a step enters, the door is crossed by the step coming from the north and not by one from the south.
		let from_north = SquarePos::new(5, 4, 0);
		assert_eq!(north_door.effect(false, from_north, HERE), blocks);
		let from_south = SquarePos::new(5, 6, 0);
		assert_eq!(north_door.effect(false, from_south, HERE), EdgeEffect::None);
	}

	#[test]
	fn v23_open_wooden_doors_and_glass_doors_let_sight_through_closed_wooden_doors_do_not() {
		let open = door(true, false, false);
		// An open door counts as standing on the other axis: a west door is crossed by a step to the north.
		assert_eq!(
			open.effect(true, HERE, step_to(0, -1)),
			EdgeEffect::LetsThrough(LineResult::ClearThroughOpenDoor)
		);
		let glass = door(false, true, true);
		assert_eq!(
			glass.effect(true, HERE, step_to(0, -1)),
			EdgeEffect::LetsThrough(LineResult::ClearThroughClosedDoor)
		);
		assert_eq!(
			door(false, false, true).effect(true, HERE, step_to(0, -1)),
			EdgeEffect::Blocks {
				is_door: true
			}
		);
	}

	#[test]
	fn v10_a_window_lets_sight_through_on_its_edge_in_every_state() {
		let window = EdgeObject {
			kind: EdgeObjectKind::Window,
			north: false,
		};
		assert_eq!(
			window.effect(true, HERE, step_to(-1, 0)),
			EdgeEffect::LetsThrough(LineResult::ClearThroughWindow)
		);
		assert_eq!(window.effect(true, HERE, step_to(0, -1)), EdgeEffect::None);
	}

	#[test]
	fn v23_a_closed_curtain_blocks_the_edge_of_its_wall_on_the_side_it_hangs() {
		let closed = |far_side| EdgeObject {
			kind: EdgeObjectKind::Curtain {
				closed: true,
				far_side,
			},
			north: true,
		};
		let blocks = EdgeEffect::Blocks {
			is_door: false,
		};
		// A curtain on the near side of a north wall: blocks the step that leaves its square to the north.
		assert_eq!(closed(false).effect(true, HERE, step_to(0, -1)), blocks);
		assert_eq!(closed(false).effect(true, HERE, step_to(0, 1)), EdgeEffect::None);
		// The far-side curtain belongs to the other square of the wall: the square to the north holds it as seen from there.
		assert_eq!(closed(true).effect(true, HERE, step_to(0, 1)), blocks);
		let open = EdgeObject {
			kind: EdgeObjectKind::Curtain {
				closed: false,
				far_side: false,
			},
			north: true,
		};
		assert_eq!(open.effect(true, HERE, step_to(0, -1)), EdgeEffect::None);
	}

	#[test]
	fn v2_barricades_and_player_built_windows_block_and_player_built_doors_block_unless_open() {
		let blocks = EdgeEffect::Blocks {
			is_door: false,
		};
		for kind in [EdgeObjectKind::Barricade, EdgeObjectKind::ThumpableWindow] {
			let object = EdgeObject {
				kind,
				north: true,
			};
			assert_eq!(object.effect(true, HERE, step_to(0, -1)), blocks);
		}
		let closed = EdgeObject {
			kind: EdgeObjectKind::ThumpableDoor {
				open: false,
			},
			north: true,
		};
		assert_eq!(
			closed.effect(true, HERE, step_to(0, -1)),
			EdgeEffect::Blocks {
				is_door: true
			}
		);
		let open = EdgeObject {
			kind: EdgeObjectKind::ThumpableDoor {
				open: true,
			},
			north: true,
		};
		assert!(matches!(open.effect(true, HERE, step_to(-1, 0)), EdgeEffect::LetsThrough(_)));
	}

	#[test]
	fn objects_have_no_effect_on_a_step_between_levels() {
		let wall_window = EdgeObject {
			kind: EdgeObjectKind::Window,
			north: true,
		};
		assert_eq!(wall_window.effect(true, HERE, SquarePos::new(5, 4, 1)), EdgeEffect::None);
	}
}

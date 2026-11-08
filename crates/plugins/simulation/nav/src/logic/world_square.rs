//! What a square of the real world looks like to a path finder: its objects turned into an [`Obstacle`], the pieces on its two
//! edges and the stairs it holds (spec `spec/sim/navigation.md` N12 and N13).
//!
//! Everything is read from the tile facts of the objects ([`WalkFacts`], worked out once per tile by the world's catalog), from
//! their kinds and, for doors and windows, from the state the world keeps (`WorldView::object_state`). What the tiles cannot say is
//! not here: pieces a player builds, a lit campfire, a farming plant and vehicles are not map tiles.

use pz_world::{
	EdgeWalk, ObjectKind, ObjectRef, ObjectState, SquarePos, SquareRef, StairsFacing, StairsPart,
	TileCatalog, WalkFacts, WorldView,
};

use crate::logic::view::{EdgePiece, NavSquare, Obstacle, Stairs};

/// The flat step from the top of a stairs to the landing one level up, for a stairs that climbs towards smaller x.
const WEST_LANDING_STEP: (i8, i8) = (-1, 0);
/// The same for a stairs that climbs towards smaller y.
const NORTH_LANDING_STEP: (i8, i8) = (0, -1);

/// The square as a path finder sees it, without the link down from a stairs below (that one reads other squares).
pub fn nav_square_of(
	world: &dyn WorldView,
	square: SquareRef<'_>,
) -> NavSquare {
	let tiles = world.tiles();
	let mut obstacle = ObstacleEvidence::default();
	let mut north = EdgeEvidence::default();
	let mut west = EdgeEvidence::default();
	let mut stairs = Stairs::default();
	for object in square.objects() {
		let walk = tiles.walk_facts(object.sprite());
		let state = door_or_window_state(world, object);
		obstacle.add(object.kind(), &walk);
		north.add(object.kind(), &walk.north, &walk, state);
		west.add(object.kind(), &walk.west, &walk, state);
		if let Some(up) = stairs_up_link(&walk) {
			stairs.up = Some(up);
		}
	}
	NavSquare {
		obstacle: obstacle.verdict(),
		north: north.verdict(),
		west: west.verdict(),
		stairs,
	}
}

/// The state of a door or a window; plain for every other kind of object, which is not asked.
fn door_or_window_state(
	world: &dyn WorldView,
	object: ObjectRef<'_>,
) -> ObjectState {
	match object.kind() {
		ObjectKind::Door | ObjectKind::Window => world.object_state(object),
		_ => ObjectState::Plain,
	}
}

/// Whether a door on the edge between two squares that touch (orthogonally) is open. False when the edge holds no door. A door is
/// asked for on its own, apart from the finder's pieces, because a zombie that walks up to a door treats an open one differently from
/// a shut one (spec N17).
pub fn door_is_open_between(
	world: &dyn WorldView,
	from: SquarePos,
	to: SquarePos,
) -> bool {
	let Some((holder, line)) = edge_holder(from, to) else {
		return false;
	};
	let Some(square) = world.square(holder) else {
		return false;
	};
	square.objects().any(|object| {
		let walk = world.tiles().walk_facts(object.sprite());
		let on_this_edge = match line {
			EdgeLine::North => walk.north.door,
			EdgeLine::West => walk.west.door,
		};
		object.kind() == ObjectKind::Door
			&& on_this_edge
			&& matches!(world.object_state(object), ObjectState::Door(door) if door.open)
	})
}

/// Which of a square's two own edges a line is.
#[derive(Clone, Copy)]
enum EdgeLine {
	North,
	West,
}

/// The square that holds the edge between two squares that touch (the north edge belongs to the square south of it, the west edge to
/// the square east of it) and which of its edges that is.
fn edge_holder(
	from: SquarePos,
	to: SquarePos,
) -> Option<(SquarePos, EdgeLine)> {
	if from.z != to.z {
		return None;
	}
	match (to.x - from.x, to.y - from.y) {
		(0, -1) => Some((from, EdgeLine::North)),
		(0, 1) => Some((to, EdgeLine::North)),
		(-1, 0) => Some((from, EdgeLine::West)),
		(1, 0) => Some((to, EdgeLine::West)),
		_ => None,
	}
}

/// The link down to a stairs below: this square is the landing above the top of a stairs whose top square is on the level below, on
/// the east side of this square (a stairs climbing west) or on its south side (climbing north). `below_east` and `below_south` are
/// those two squares of the level below.
pub fn stairs_down_link(
	world: &dyn WorldView,
	below_east: Option<SquareRef<'_>>,
	below_south: Option<SquareRef<'_>>,
) -> Option<(i8, i8)> {
	let tiles = world.tiles();
	let top_climbing = |square: Option<SquareRef<'_>>, facing: StairsFacing| {
		square.is_some_and(|square| square.objects().any(|object| is_top_of(tiles, object, facing)))
	};
	if top_climbing(below_east, StairsFacing::West) {
		return Some((1, 0));
	}
	if top_climbing(below_south, StairsFacing::North) {
		return Some((0, 1));
	}
	None
}

fn is_top_of(
	tiles: &TileCatalog,
	object: ObjectRef<'_>,
	facing: StairsFacing,
) -> bool {
	tiles
		.walk_facts(object.sprite())
		.stairs
		.is_some_and(|tile| tile.part == StairsPart::Top && tile.facing == facing)
}

fn stairs_up_link(walk: &WalkFacts) -> Option<(i8, i8)> {
	let tile = walk.stairs?;
	if tile.part != StairsPart::Top {
		return None;
	}
	Some(match tile.facing {
		StairsFacing::West => WEST_LANDING_STEP,
		StairsFacing::North => NORTH_LANDING_STEP,
	})
}

/// An open garage door puts no piece on its edge: the oracle's route through one carries no crossing point (spec question
/// sim.nav.opengarage.001; every other open door, and a shut garage door, is a crossing).
fn is_open_garage_door(
	walk: &WalkFacts,
	state: ObjectState,
) -> bool {
	walk.garage_door && matches!(state, ObjectState::Door(door) if door.open)
}

/// What the objects of a square say about the square itself.
#[derive(Default)]
struct ObstacleEvidence {
	solid: bool,
	furniture: bool,
	vegetation: bool,
}

impl ObstacleEvidence {
	fn add(
		&mut self,
		kind: ObjectKind,
		walk: &WalkFacts,
	) {
		self.solid |= walk.solid;
		// Furniture made for outdoors (park benches, public bins) is walked through by the oracle's routes; indoor furniture is not.
		self.furniture |= walk.solid_trans && !walk.outdoor;
		// A tree that is not solid is a small tree: a bush for walkers (spec N12).
		self.vegetation |= walk.bush || kind == ObjectKind::Tree;
	}

	/// A solid object decides before furniture, furniture before plants.
	fn verdict(&self) -> Obstacle {
		if self.solid {
			Obstacle::Solid
		} else if self.furniture {
			Obstacle::Furniture
		} else if self.vegetation {
			Obstacle::Vegetation
		} else {
			Obstacle::None
		}
	}
}

/// What the objects of a square put on one of its two edges.
#[derive(Default)]
struct EdgeEvidence {
	door_leaf: bool,
	door_gap: bool,
	window_object: bool,
	window_object_collides: bool,
	/// A window object whose sash is open and that has no barricade across it.
	window_open: bool,
	window_hole: bool,
	wall: bool,
	tall_fence: bool,
	low_fence: bool,
}

impl EdgeEvidence {
	fn add(
		&mut self,
		kind: ObjectKind,
		edge: &EdgeWalk,
		walk: &WalkFacts,
		state: ObjectState,
	) {
		self.door_leaf |=
			kind == ObjectKind::Door && edge.door && !is_open_garage_door(walk, state);
		self.door_gap |= edge.door_gap;
		if kind == ObjectKind::Window && edge.window {
			self.window_object = true;
			self.window_object_collides |= edge.collides;
			self.window_open |= matches!(state, ObjectState::Window(window) if window.open && window.barricade.is_none());
			return;
		}
		if !edge.collides || (kind == ObjectKind::Door && edge.door) {
			return;
		}
		if edge.window {
			self.window_hole = true;
		} else if edge.tall_fence {
			self.tall_fence = true;
		} else if edge.low_fence {
			// A piece of furniture the player can pick up (an office partition) is not a barrier (spec N12, "a low office partition").
			self.low_fence |= !walk.moveable;
		} else {
			self.wall = true;
		}
	}

	/// A door or its gap decides before a window, a window before a wall, a wall before a fence.
	fn verdict(&self) -> EdgePiece {
		if self.door_leaf || self.door_gap {
			EdgePiece::Door
		} else if self.window_object {
			self.window_piece()
		} else if self.window_hole {
			EdgePiece::WindowHole
		} else if self.wall {
			EdgePiece::Wall
		} else if self.tall_fence {
			EdgePiece::TallFence
		} else if self.low_fence {
			EdgePiece::LowFence
		} else {
			EdgePiece::None
		}
	}

	/// A window that sits in a wall hole, or whose own tile closes the edge, is a window as the map builds it; a window object alone
	/// on a bare edge is a sash nobody crosses (spec N12). It is open when its sash is open and nothing is barricaded across it; a
	/// smashed window or one with its glass out costs what a shut one does (N12: closed, locked, smashed or barricaded alike).
	fn window_piece(&self) -> EdgePiece {
		if self.window_hole || self.window_object_collides {
			EdgePiece::Window {
				open: self.window_open,
			}
		} else {
			EdgePiece::BareSash
		}
	}
}

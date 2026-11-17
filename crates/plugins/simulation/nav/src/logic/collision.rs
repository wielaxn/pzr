//! Whether a character can cross from one square to the next, and whether it can climb over what is in the way (spec
//! `sim/movement-combat.md`, W1 to W4). Plain functions over a [`WorldView`].
//!
//! An edge is the line between two side-neighbouring squares on one level. The wall pieces, windows and doors on it are
//! kept in the squares on its east and south sides: the north edge of a square is the line to its northern neighbour,
//! the west edge the line to its western neighbour (spec map-files and vision V1).
//!
//! - [`can_step`]: the edge has no wall piece, no window and no closed door (W1).
//! - [`can_hop`]: a window is always climbable; a wall piece is climbable when it is a low wall or fence (W3).
//! - [`square_is_free`]: the separate test that refuses a square with a solid object in it (W2).
//!
//! Not here (W4): other characters and vehicles as obstacles, pushable furniture, stairs, levels above 0, sloped
//! surfaces and how a moving character slides along an edge; the server has no collision for a player's own walk.

use pz_world::{ObjectKind, ObjectRef, ObjectState, SpriteId, SquareFlags, SquarePos, WorldView};

/// The tile flags of a piece that collides on the north (west) edge of its square.
const NORTH_COLLIDE_FLAG: &str = "collideN";
const WEST_COLLIDE_FLAG: &str = "collideW";
/// The tile flags of a low wall or fence that can be climbed over, on the north (west) edge (tile definitions P5).
const NORTH_HOPPABLE_FLAG: &str = "HoppableN";
const WEST_HOPPABLE_FLAG: &str = "HoppableW";
/// The tile flags of a see-through wall piece (a chain-link fence, a glass wall) on the north (west) edge: the wall flags of the opaque pieces are `WallN` and `WallW`.
const NORTH_SEE_THROUGH_WALL_FLAG: &str = "WallNTrans";
const WEST_SEE_THROUGH_WALL_FLAG: &str = "WallWTrans";
/// The tile flag or property of a window piece, and of a door piece, on the north (west) edge (tile definitions P4).
const NORTH_WINDOW_NAME: &str = "WindowN";
const WEST_WINDOW_NAME: &str = "WindowW";
const NORTH_DOOR_FLAG: &str = "doorN";
const WEST_DOOR_FLAG: &str = "doorW";

/// Which of a square's two edge lines a piece sits on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum EdgeLine {
	North,
	West,
}

impl EdgeLine {
	fn collide_flag(self) -> &'static str {
		match self {
			EdgeLine::North => NORTH_COLLIDE_FLAG,
			EdgeLine::West => WEST_COLLIDE_FLAG,
		}
	}

	fn hoppable_flag(self) -> &'static str {
		match self {
			EdgeLine::North => NORTH_HOPPABLE_FLAG,
			EdgeLine::West => WEST_HOPPABLE_FLAG,
		}
	}

	fn see_through_wall_flag(self) -> &'static str {
		match self {
			EdgeLine::North => NORTH_SEE_THROUGH_WALL_FLAG,
			EdgeLine::West => WEST_SEE_THROUGH_WALL_FLAG,
		}
	}

	fn window_name(self) -> &'static str {
		match self {
			EdgeLine::North => NORTH_WINDOW_NAME,
			EdgeLine::West => WEST_WINDOW_NAME,
		}
	}

	fn door_flag(self) -> &'static str {
		match self {
			EdgeLine::North => NORTH_DOOR_FLAG,
			EdgeLine::West => WEST_DOOR_FLAG,
		}
	}
}

/// The line between two side-neighbouring squares: the square that holds its pieces and which of its lines it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Edge {
	holder: SquarePos,
	line: EdgeLine,
}

/// The edge between `from` and `to`, or `None` when they are not side-neighbours on one level.
fn edge_between(
	from: SquarePos,
	to: SquarePos,
) -> Option<Edge> {
	if from.z != to.z {
		return None;
	}
	match (to.x - from.x, to.y - from.y) {
		(0, -1) => Some(Edge {
			holder: from,
			line: EdgeLine::North,
		}),
		(0, 1) => Some(Edge {
			holder: to,
			line: EdgeLine::North,
		}),
		(-1, 0) => Some(Edge {
			holder: from,
			line: EdgeLine::West,
		}),
		(1, 0) => Some(Edge {
			holder: to,
			line: EdgeLine::West,
		}),
		_ => None,
	}
}

/// What lies on an edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EdgeContents {
	/// A wall piece, a low wall or a fence.
	pub wall_piece: bool,
	/// A window.
	pub window: bool,
	/// A window with an opening (open, smashed or with its glass out) and no barricade across it: a character walks through it.
	pub window_passable: bool,
	/// A door that is shut, or open with a barricade across it.
	pub closed_door: bool,
	/// A door that is open and free of any barricade.
	pub open_door: bool,
	/// A wall piece on the edge is a low wall or fence that can be climbed over.
	pub hoppable_wall: bool,
	/// A piece that collides on the edge carries the edge's hoppable flag: a low fence, a low wall or a gate.
	pub low_fence_piece: bool,
	/// A piece that collides on the edge is not hoppable: a wall, a post or an empty window frame.
	pub unhoppable_piece: bool,
	/// A piece that collides on the edge is not see-through: a wall or a tall wooden fence. A tall chain-link fence is see-through.
	pub opaque_piece: bool,
}

impl EdgeContents {
	/// A running character that is blocked here vaults the edge (player-traversal TF7): a low fence, low wall or gate lies on it and no piece
	/// that cannot be hopped shares it.
	pub fn is_vaultable(&self) -> bool {
		self.low_fence_piece && !self.unhoppable_piece
	}

	/// W1 (movement-combat), W1 and D1 (doors-windows): the edge stops walking when it carries a wall piece, a window that nobody can
	/// walk through (shut, or barricaded however it stands) or a door that is shut or barricaded.
	pub fn blocks_walking(&self) -> bool {
		self.wall_piece || (self.window && !self.window_passable) || self.closed_door
	}
}

/// Whether the object has the tile flag on its sprite.
fn sprite_has_flag(
	world: &dyn WorldView,
	sprite: SpriteId,
	flag: &str,
) -> bool {
	world.tiles().sprite(sprite).is_some_and(|definition| definition.has_flag(flag))
}

/// Whether the sprite has the name as a flag or as a property (the window keys are both, tile definitions P4).
fn sprite_has_name(
	world: &dyn WorldView,
	sprite: SpriteId,
	name: &str,
) -> bool {
	world
		.tiles()
		.sprite(sprite)
		.is_some_and(|definition| definition.has_flag(name) || definition.property(name).is_some())
}

/// Adds one object of the edge's holder square to what lies on the edge.
///
/// The kind of the object decides first: a door counts by its state whatever its sprite collides with, a window by its
/// window property, an empty window frame is a low wall that can be climbed (measured in the shares of W3: the wall
/// edges that can be climbed are the low walls and fences plus the window frames). Anything else that collides on the
/// line is a wall piece, climbable when its tile is flagged hoppable.
fn add_object(
	world: &dyn WorldView,
	edge: Edge,
	object: ObjectRef<'_>,
	contents: &mut EdgeContents,
) {
	let sprite = object.sprite();
	let line = edge.line;
	let collides = sprite_has_flag(world, sprite, line.collide_flag());
	match object.kind() {
		ObjectKind::Door => {
			if collides || sprite_has_flag(world, sprite, line.door_flag()) {
				contents.low_fence_piece |= sprite_has_flag(world, sprite, line.hoppable_flag());
				match world.object_state(object) {
					ObjectState::Door(door) if !door.blocks_walking() => contents.open_door = true,
					_ => contents.closed_door = true,
				}
			}
		}
		ObjectKind::Window => {
			if sprite_has_name(world, sprite, line.window_name()) {
				contents.window = true;
				contents.window_passable |= matches!(
					world.object_state(object),
					ObjectState::Window(window) if window.is_passable()
				);
			}
		}
		ObjectKind::WindowFrame if collides => {
			contents.wall_piece = true;
			contents.hoppable_wall = true;
			contents.unhoppable_piece = true;
			contents.opaque_piece = true;
		}
		_ if collides => {
			let hoppable = sprite_has_flag(world, sprite, line.hoppable_flag());
			contents.wall_piece = true;
			contents.hoppable_wall |= hoppable;
			contents.low_fence_piece |= hoppable;
			contents.unhoppable_piece |= !hoppable;
			contents.opaque_piece |= !sprite_has_flag(world, sprite, line.see_through_wall_flag());
		}
		_ => {}
	}
}

/// What lies on the edge between two side-neighbouring squares. Empty when they are not neighbours or the square that
/// holds the edge's pieces does not exist.
pub fn edge_contents(
	world: &dyn WorldView,
	from: SquarePos,
	to: SquarePos,
) -> EdgeContents {
	let mut contents = EdgeContents::default();
	let Some(edge) = edge_between(from, to) else {
		return contents;
	};
	if let Some(square) = world.square(edge.holder) {
		for object in square.objects() {
			add_object(world, edge, object, &mut contents);
		}
	}
	contents
}

/// W1: whether a character can walk from `from` to the side-neighbouring square `to`: both squares exist and the edge
/// between them has no wall piece, no window and no closed door. A solid object in `to` does not stop this test; see
/// [`square_is_free`].
pub fn can_step(
	world: &dyn WorldView,
	from: SquarePos,
	to: SquarePos,
) -> bool {
	edge_between(from, to).is_some()
		&& world.square(from).is_some()
		&& world.square(to).is_some()
		&& !edge_contents(world, from, to).blocks_walking()
}

/// W3: whether a character can climb across the edge: a window always (barricades are a separate matter), a wall
/// piece when it is a low wall or fence. A closed door alone cannot be climbed, and an open edge needs no climb.
pub fn can_hop(
	world: &dyn WorldView,
	from: SquarePos,
	to: SquarePos,
) -> bool {
	if world.square(from).is_none() || world.square(to).is_none() {
		return false;
	}
	let contents = edge_contents(world, from, to);
	contents.window || (contents.wall_piece && contents.hoppable_wall)
}

/// W1 (doors-windows): whether a character can climb through the window on the edge: it has an opening and nothing is barricaded
/// across it. A shut window can be hopped (`can_hop`) but not climbed through.
pub fn can_climb_through(
	world: &dyn WorldView,
	from: SquarePos,
	to: SquarePos,
) -> bool {
	if world.square(from).is_none() || world.square(to).is_none() {
		return false;
	}
	edge_contents(world, from, to).window_passable
}

/// W2: whether the square is free for a character to stand in: it exists and has no solid object (a tree, a piece of
/// furniture). Characters and vehicles standing there are not looked at (W4).
pub fn square_is_free(
	world: &dyn WorldView,
	pos: SquarePos,
) -> bool {
	world.square(pos).is_some_and(|square| !square.flags().has(SquareFlags::SOLID))
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_world::fake::{FlatObject, FlatWorld, flat_catalog};

	fn world_with(squares: &[((i32, i32), &[FlatObject])]) -> FlatWorld {
		let catalog = flat_catalog(&[
			("floor_0", &["solidfloor"], &[]),
			("wall_n_0", &["collideN", "cutN"], &["WallN"]),
			("wall_w_0", &["collideW", "cutW"], &["WallW"]),
			("fence_n_0", &["collideN", "HoppableN", "transparentN"], &["HoppableN"]),
			("door_n_0", &["collideN", "doorN"], &[]),
			("window_n_0", &["transparentN"], &["WindowN"]),
			("frame_n_0", &["collideN", "transparentN"], &["WindowN"]),
			("crate_0", &["solid"], &[]),
		]);
		squares.iter().fold(FlatWorld::new(catalog), |world, ((x, y), objects)| {
			world.with_square((*x, *y, 0), objects)
		})
	}

	fn floor() -> FlatObject {
		FlatObject::plain("floor_0")
	}

	fn at(
		x: i32,
		y: i32,
	) -> SquarePos {
		SquarePos::new(x, y, 0)
	}

	// W1: the north wall of (1,1) stops the step between (1,1) and (1,0) in both directions, not the ones beside it.
	#[test]
	fn a_wall_piece_stops_walking_across_its_edge_in_both_directions() {
		let world = world_with(&[
			((1, 0), &[floor()]),
			((1, 1), &[floor(), FlatObject::plain("wall_n_0")]),
			((2, 1), &[floor()]),
		]);
		assert!(!can_step(&world, at(1, 1), at(1, 0)));
		assert!(!can_step(&world, at(1, 0), at(1, 1)));
		assert!(can_step(&world, at(1, 1), at(2, 1)));
	}

	#[test]
	fn a_west_wall_piece_stops_the_step_to_the_west_and_back() {
		let world = world_with(&[
			((0, 1), &[floor()]),
			((1, 1), &[floor(), FlatObject::plain("wall_w_0")]),
		]);
		assert!(!can_step(&world, at(1, 1), at(0, 1)));
		assert!(!can_step(&world, at(0, 1), at(1, 1)));
	}

	#[test]
	fn a_window_and_a_closed_door_stop_walking() {
		let world = world_with(&[
			((0, 0), &[floor()]),
			((0, 1), &[floor(), FlatObject::of_kind("window_n_0", ObjectKind::Window)]),
			((1, 0), &[floor()]),
			((1, 1), &[floor(), FlatObject::of_kind("door_n_0", ObjectKind::Door)]),
		]);
		assert!(!can_step(&world, at(0, 0), at(0, 1)));
		assert!(!can_step(&world, at(1, 0), at(1, 1)));
	}

	// W3: a window can always be climbed; a closed door alone cannot; a wall only if it is a low wall or fence.
	#[test]
	fn windows_are_hoppable_doors_alone_are_not_and_walls_only_when_low() {
		let world = world_with(&[
			((0, 0), &[floor()]),
			((0, 1), &[floor(), FlatObject::of_kind("window_n_0", ObjectKind::Window)]),
			((1, 0), &[floor()]),
			((1, 1), &[floor(), FlatObject::of_kind("door_n_0", ObjectKind::Door)]),
			((2, 0), &[floor()]),
			((2, 1), &[floor(), FlatObject::plain("fence_n_0")]),
			((3, 0), &[floor()]),
			((3, 1), &[floor(), FlatObject::plain("wall_n_0")]),
			((4, 0), &[floor()]),
			((4, 1), &[floor(), FlatObject::of_kind("frame_n_0", ObjectKind::WindowFrame)]),
		]);
		assert!(can_hop(&world, at(0, 0), at(0, 1)));
		assert!(!can_hop(&world, at(1, 0), at(1, 1)));
		assert!(can_hop(&world, at(2, 0), at(2, 1)));
		assert!(!can_step(&world, at(2, 0), at(2, 1)), "a fence still blocks walking");
		assert!(!can_hop(&world, at(3, 0), at(3, 1)));
		assert!(can_hop(&world, at(4, 0), at(4, 1)), "an empty window frame is a low wall");
		assert!(!can_step(&world, at(4, 0), at(4, 1)));
	}

	// player-traversal TF7: a runner vaults a low fence, not a wall, an empty window frame or a fence with a wall piece on the same edge.
	#[test]
	fn only_an_edge_of_low_fences_alone_is_vaultable() {
		let world = world_with(&[
			((0, 0), &[floor()]),
			((0, 1), &[floor(), FlatObject::plain("fence_n_0")]),
			((1, 0), &[floor()]),
			((1, 1), &[floor(), FlatObject::plain("wall_n_0")]),
			((2, 0), &[floor()]),
			((2, 1), &[floor(), FlatObject::of_kind("frame_n_0", ObjectKind::WindowFrame)]),
			((3, 0), &[floor()]),
			((3, 1), &[floor(), FlatObject::plain("fence_n_0"), FlatObject::plain("wall_n_0")]),
			((4, 0), &[floor()]),
			((4, 1), &[floor()]),
		]);
		let vaultable = |x| edge_contents(&world, at(x, 0), at(x, 1)).is_vaultable();
		assert!(vaultable(0));
		assert!(!vaultable(1) && !vaultable(2) && !vaultable(3) && !vaultable(4));
	}

	// W2: a solid object does not stop the edge test, the free-square test refuses the square.
	#[test]
	fn a_solid_object_is_refused_by_the_free_square_test_not_by_the_edge_test() {
		let world =
			world_with(&[((0, 0), &[floor()]), ((1, 0), &[floor(), FlatObject::plain("crate_0")])]);
		assert!(can_step(&world, at(0, 0), at(1, 0)));
		assert!(!square_is_free(&world, at(1, 0)));
		assert!(square_is_free(&world, at(0, 0)));
	}

	#[test]
	fn squares_that_are_not_neighbours_or_do_not_exist_are_not_steps() {
		let world = world_with(&[((0, 0), &[floor()]), ((2, 0), &[floor()])]);
		assert!(!can_step(&world, at(0, 0), at(2, 0)));
		assert!(!can_step(&world, at(0, 0), at(0, 1)));
		assert!(!can_step(&world, at(0, 0), SquarePos::new(0, 0, 1)));
	}
}

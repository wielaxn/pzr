//! The collision queries over the world's squares.

use pz_nav::collision::edge_contents;
use pz_world::{SquareFlags, SquarePos, WorldView};

use crate::logic::square_entry::square_stops_walking;
use crate::types::{Blocker, Cell, CollisionView, FarSquare, JoinedWalkFacts};

/// The squares of one level of the world as the player's collision reads them.
pub struct TerrainCollision<'w> {
	world: &'w dyn WorldView,
	level: i32,
}

impl<'w> TerrainCollision<'w> {
	/// The collision over `world` on `level`. A square is read from its own objects (they are few), so nothing is kept between queries.
	pub fn new(
		world: &'w dyn WorldView,
		level: i32,
	) -> TerrainCollision<'w> {
		TerrainCollision {
			world,
			level,
		}
	}

	fn position(
		&self,
		cell: Cell,
	) -> SquarePos {
		SquarePos::new(cell.0, cell.1, self.level)
	}

	/// The joined walking facts of a square's objects (none when the square is not loaded).
	fn joined_facts(
		&self,
		cell: Cell,
	) -> JoinedWalkFacts {
		let Some(square) = self.world.square(self.position(cell)) else {
			return JoinedWalkFacts::default();
		};
		let tiles = self.world.tiles();
		JoinedWalkFacts::of_objects(
			square.objects().map(|object| tiles.walk_facts(object.sprite())),
		)
	}
}

/// The tile flag of water (tile definitions).
const WATER_FLAG: &str = "water";

impl TerrainCollision<'_> {
	/// Whether any object on the square is water.
	fn holds_water(
		&self,
		square: pz_world::SquareRef<'_>,
	) -> bool {
		let tiles = self.world.tiles();
		square.objects().any(|object| {
			tiles.sprite(object.sprite()).is_some_and(|sprite| sprite.has_flag(WATER_FLAG))
		})
	}

	/// Whether the square has a floor to stand on: a solid floor object, or a stairs tile.
	fn has_standing_floor(
		&self,
		square: pz_world::SquareRef<'_>,
	) -> bool {
		let tiles = self.world.tiles();
		square.flags().has(SquareFlags::SOLID_FLOOR)
			|| square.objects().any(|object| tiles.walk_facts(object.sprite()).stairs.is_some())
	}
}

impl CollisionView for TerrainCollision<'_> {
	fn edge_blocker(
		&self,
		from: Cell,
		to: Cell,
	) -> Option<Blocker> {
		let contents = edge_contents(self.world, self.position(from), self.position(to));
		if contents.is_vaultable() {
			Some(Blocker::LowFence)
		// pzr:dev D091 a tall fence is reported as a wall piece, like a wall, until the tile data tells walls from fences apart for the sprint fall
		} else if contents.wall_piece {
			Some(Blocker::Wall)
		} else if contents.window {
			// The walking player does not pass a window, open or shut (PK2); the climb is a later slice.
			Some(Blocker::Window)
		} else if contents.closed_door {
			Some(Blocker::ClosedDoor)
		} else {
			None
		}
	}

	/// W5 of the movement spec, joined to the oracle's collision matrix (golden `player_collide_matrix`, the 3,872 side pairs), and OB1 and
	/// OB2 of `sim/object-collision.md`: a square cannot be entered when it is not loaded, or an object on it is solid or solid-but-see-through
	/// (`solidtrans`: tables, counters, shelves, cookers, seats that fill the square), furniture made for outdoors (a porch table) included;
	/// a see-through one can be entered where a low fence or a window sits on it or beside it. A piece with only the placement-blocking
	/// property is walked into, and bushes and plants are not obstacles. (The path finder, which zombies use, walks through outdoor
	/// furniture: that is its own rule, not this one.)
	fn square_blocked(
		&self,
		at: Cell,
	) -> bool {
		if self.world.square(self.position(at)).is_none() {
			return true;
		}
		let own = self.joined_facts((at.0, at.1));
		let south = self.joined_facts((at.0, at.1 + 1));
		let east = self.joined_facts((at.0 + 1, at.1));
		square_stops_walking(own, south, east)
	}

	fn far_square(
		&self,
		at: Cell,
	) -> FarSquare {
		let Some(square) = self.world.square(self.position(at)) else {
			return FarSquare {
				exists: false,
				..FarSquare::OPEN_GROUND
			};
		};
		let facts = self.joined_facts(at);
		FarSquare {
			exists: true,
			water: self.holds_water(square),
			solid_floor: self.has_standing_floor(square),
			blocked: facts.solid,
			counter: facts.solid_trans && !facts.solid,
		}
	}
}

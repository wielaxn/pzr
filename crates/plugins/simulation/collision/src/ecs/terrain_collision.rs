//! The collision queries over the world's squares.

use pz_nav::collision::edge_contents;
use pz_world::{SquarePos, WorldView};

use crate::types::{Blocker, Cell, CollisionView};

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
}

impl CollisionView for TerrainCollision<'_> {
	fn edge_blocker(
		&self,
		from: Cell,
		to: Cell,
	) -> Option<Blocker> {
		let contents = edge_contents(self.world, self.position(from), self.position(to));
		// pzr:dev D091 a tall fence is reported as a wall piece, like a wall, until the tile data tells walls from fences apart for the sprint fall
		if contents.wall_piece {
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

	/// W5 of the movement spec, joined to the oracle's collision matrix (golden `player_collide_matrix`, the 3,872 side pairs): a square
	/// cannot be entered when it is not loaded, or an object on it is solid or solid-but-see-through (`solidtrans`: tables, counters,
	/// shelves, cookers, seats that fill the square), furniture made for outdoors (a porch table) included. A piece with only the
	/// placement-blocking property is walked into, and bushes and plants are not obstacles. (The path finder, which zombies use, walks
	/// through outdoor furniture: that is its own rule, not this one.)
	fn square_blocked(
		&self,
		at: Cell,
	) -> bool {
		let Some(square) = self.world.square(self.position(at)) else {
			return true;
		};
		square.objects().any(|object| {
			let facts = self.world.tiles().walk_facts(object.sprite());
			facts.solid || facts.solid_trans
		})
	}
}

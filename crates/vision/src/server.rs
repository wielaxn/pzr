//! What the dedicated server keeps per connected player: could-see only (spec `spec/sim/vision.md` S2, S3).
//!
//! The server has no cone, no circle and no memory. For each player it keeps a block of squares centred on the player's square
//! with one could-see flag per square, recalculated only when the player's square or level has changed since the last time (a
//! player who stands still is not recalculated, so a door that opens beside him changes the block only at his next step) and
//! never while the server's map is being loaded. A thing standing on a square is shown to the player when the square is
//! could-see in the block; a square outside the block is not seen.
//!
//! The diagonal step is tested from one side only (S3a, measured: it reproduces the server's flags exactly in two of three
//! scenes). The size of the block, 96 by 96, is source only. Only the player's own level is computed.

use pz_core::LocalPlayerId;
use pz_world::{SquareArea, SquarePos, WorldView};

use crate::block::SightBlock;
use crate::field::{SightField, could_see_field};
use crate::line::LineOptions;
use crate::step::DiagonalTest;
use crate::tunables::ServerTunables;

/// What an update of a player's block did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServerSightUpdate {
	/// The block was recalculated for a new square or level.
	Recalculated,
	/// The player stands where the block was last calculated for: nothing to do.
	Unchanged,
	/// The map is being loaded: nothing was calculated, and the next update tries again.
	Deferred,
}

/// The could-see block of one connected player.
#[derive(Debug, Clone)]
pub struct ServerSight {
	player: LocalPlayerId,
	block_side: i32,
	calculated_for: Option<SquarePos>,
	field: Option<SightField>,
}

impl ServerSight {
	/// A player's block, empty until the first update.
	pub fn new(player: LocalPlayerId, tunables: &ServerTunables) -> ServerSight {
		ServerSight {
			player,
			block_side: tunables.block_side,
			calculated_for: None,
			field: None,
		}
	}

	/// The player the block belongs to.
	pub fn player(&self) -> LocalPlayerId {
		self.player
	}

	/// Recalculates the block when the player's square or level changed. `map_loading` says the server is loading map data.
	pub fn update(
		&mut self,
		world: &dyn WorldView,
		player_square: SquarePos,
		map_loading: bool,
	) -> ServerSightUpdate {
		if map_loading {
			return ServerSightUpdate::Deferred;
		}
		if self.calculated_for == Some(player_square) {
			return ServerSightUpdate::Unchanged;
		}
		let half = self.block_side / 2;
		let area = SquareArea::new(
			(player_square.x - half, player_square.y - half),
			(
				player_square.x - half + self.block_side,
				player_square.y - half + self.block_side,
			),
		);
		let block = SightBlock::read(world, area, player_square.z..=player_square.z);
		let options = LineOptions {
			ignore_doors: false,
			diagonal: DiagonalTest::TargetSideOnly,
		};
		self.field = Some(could_see_field(&block, player_square, area, options));
		self.calculated_for = Some(player_square);
		ServerSightUpdate::Recalculated
	}

	/// Whether a thing on `pos` is seen by the player: the square is could-see in the block (false outside it, on another
	/// level, and before the first update).
	pub fn sees(&self, pos: SquarePos) -> bool {
		let Some(field) = &self.field else {
			return false;
		};
		pos.z == field.level() && field.could_see(pos.x, pos.y)
	}

	/// The block as last calculated.
	pub fn field(&self) -> Option<&SightField> {
		self.field.as_ref()
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_world::FlatWorld;
	use pz_world::fake::FlatObject;

	fn world(solid_at: &[(i32, i32)]) -> FlatWorld {
		let tiles =
			pz_world::fake::flat_catalog(&[("grass_0", &[], &[]), ("crate_0", &["solid"], &[])]);
		let mut world = FlatWorld::new(tiles);
		for y in 0..40 {
			for x in 0..40 {
				let sprite = if solid_at.contains(&(x, y)) {
					"crate_0"
				} else {
					"grass_0"
				};
				world = world.with_square((x, y, 0), &[FlatObject::plain(sprite)]);
			}
		}
		world
	}

	fn server() -> ServerSight {
		ServerSight::new(LocalPlayerId::FIRST, &ServerTunables { block_side: 16 })
	}

	#[test]
	fn s2_the_block_is_calculated_once_and_again_only_when_the_players_square_changes() {
		let open = world(&[]);
		let mut sight = server();
		let here = SquarePos::new(20, 20, 0);
		assert_eq!(
			sight.update(&open, here, false),
			ServerSightUpdate::Recalculated
		);
		assert_eq!(
			sight.update(&open, here, false),
			ServerSightUpdate::Unchanged
		);
		let moved = SquarePos::new(21, 20, 0);
		assert_eq!(
			sight.update(&open, moved, false),
			ServerSightUpdate::Recalculated
		);
		let upstairs = SquarePos::new(21, 20, 1);
		assert_eq!(
			sight.update(&open, upstairs, false),
			ServerSightUpdate::Recalculated
		);
	}

	#[test]
	fn s2_nothing_is_calculated_while_the_map_loads() {
		let open = world(&[]);
		let mut sight = server();
		let here = SquarePos::new(20, 20, 0);
		assert_eq!(sight.update(&open, here, true), ServerSightUpdate::Deferred);
		assert!(!sight.sees(here));
		assert_eq!(
			sight.update(&open, here, false),
			ServerSightUpdate::Recalculated
		);
		assert!(sight.sees(here));
	}

	#[test]
	fn s2_a_square_outside_the_block_or_behind_a_wall_is_not_seen_and_the_block_is_centred_on_the_player()
	 {
		let walled = world(&[(20, 17)]);
		let mut sight = server();
		sight.update(&walled, SquarePos::new(20, 20, 0), false);
		assert!(
			sight.sees(SquarePos::new(23, 14, 0)),
			"in the open, to the side of the crate"
		);
		assert!(!sight.sees(SquarePos::new(20, 17, 0)), "the crate itself");
		assert!(!sight.sees(SquarePos::new(20, 15, 0)), "behind the crate");
		assert!(
			sight.sees(SquarePos::new(12, 12, 0)),
			"a block of 16 reaches 8 squares north-west"
		);
		assert!(!sight.sees(SquarePos::new(11, 20, 0)), "and not 9");
		assert!(
			sight.sees(SquarePos::new(27, 20, 0)),
			"7 squares south-east"
		);
		assert!(!sight.sees(SquarePos::new(28, 20, 0)), "and not 8");
		assert!(
			!sight.sees(SquarePos::new(20, 20, 1)),
			"another level is not computed"
		);
		assert_eq!(sight.player(), LocalPlayerId::FIRST);
	}
}

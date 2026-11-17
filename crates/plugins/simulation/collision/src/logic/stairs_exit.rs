//! The level a step is tested on when a character leaves the top of a stairs (STAIRS-TOP; player-traversal TV23).
//!
//! The top piece of a stairs lies on the lower level, and the walls of that level close the stairwell round it: the end of a basement's
//! stairs runs into the basement wall, the top of a staircase in a house into the wall of the room below. The character still walks out
//! at the high end: the stock's walk up a basement stairs and up a house's stairs (golden runs `stairstop-20261116T014704Z-64458c`,
//! `clean-terrain`) is not stopped by those walls, and it steps onto the level above where its height reaches it. So a step that leaves
//! the top piece towards its high end is tested against the squares of the level above, where the way out is.

use pz_world::{StairsFacing, StairsPart, StairsTile, WorldView};

use super::floor::stairs_on;

/// Whether `step` moves towards the high end of a stairs that climbs `facing`: west for stairs that climb west, north for those that
/// climb north.
fn climbs(
	facing: StairsFacing,
	step: (f64, f64),
) -> bool {
	match facing {
		StairsFacing::West => step.0 < 0.0,
		StairsFacing::North => step.1 < 0.0,
	}
}

/// Whether a step from a stairs piece leaves the stairs through the high end of the top piece.
fn leaves_through_the_top(
	piece: StairsTile,
	step: (f64, f64),
) -> bool {
	piece.part == StairsPart::Top && climbs(piece.facing, step)
}

/// The level the step of a character at `place` on `level` is tested on: the level above when the character stands on the top piece of
/// a stairs and the step moves towards its high end, its own level otherwise.
pub fn step_level(
	world: &dyn WorldView,
	place: (f64, f64),
	level: i32,
	step: (f64, f64),
) -> i32 {
	match stairs_on(world, place, level) {
		Some(piece) if leaves_through_the_top(piece, step) => level + 1,
		_ => level,
	}
}

#[cfg(test)]
mod tests {
	use pz_world::FlatWorld;
	use pz_world::fake::{FlatObject, flat_catalog_with_types};

	use super::*;

	/// A stairs climbing north in column 5 (bottom at y 8, middle 7, top 6) and one climbing west in row 2 (bottom at x 8, middle 7, top 6).
	fn two_stairways() -> FlatWorld {
		let tiles = flat_catalog_with_types(&[
			("stairs_bn", Some("stairsBN"), &[], &[]),
			("stairs_mn", Some("stairsMN"), &[], &[]),
			("stairs_tn", Some("stairsTN"), &[], &[]),
			("stairs_bw", Some("stairsBW"), &[], &[]),
			("stairs_mw", Some("stairsMW"), &[], &[]),
			("stairs_tw", Some("stairsTW"), &[], &[]),
		]);
		let mut world = FlatWorld::new(tiles);
		for (y, name) in [(8, "stairs_bn"), (7, "stairs_mn"), (6, "stairs_tn")] {
			world = world.with_square((5, y, 0), &[FlatObject::plain(name)]);
		}
		for (x, name) in [(8, "stairs_bw"), (7, "stairs_mw"), (6, "stairs_tw")] {
			world = world.with_square((x, 2, 0), &[FlatObject::plain(name)]);
		}
		world
	}

	#[test]
	fn a_step_up_off_the_top_piece_is_tested_on_the_level_above() {
		let world = two_stairways();
		assert_eq!(step_level(&world, (5.5, 6.4), 0, (0.0, -0.03)), 1);
		assert_eq!(step_level(&world, (5.5, 6.4), 0, (-0.02, -0.03)), 1);
		assert_eq!(step_level(&world, (6.4, 2.5), 0, (-0.03, 0.0)), 1);
	}

	#[test]
	fn a_step_back_down_or_along_the_top_piece_stays_on_its_level() {
		let world = two_stairways();
		assert_eq!(step_level(&world, (5.5, 6.4), 0, (0.0, 0.03)), 0);
		assert_eq!(step_level(&world, (5.5, 6.4), 0, (0.03, 0.0)), 0);
		assert_eq!(step_level(&world, (6.4, 2.5), 0, (0.0, -0.03)), 0);
	}

	#[test]
	fn the_middle_and_bottom_pieces_and_open_ground_stay_on_their_level() {
		let world = two_stairways();
		assert_eq!(step_level(&world, (5.5, 7.5), 0, (0.0, -0.03)), 0);
		assert_eq!(step_level(&world, (5.5, 8.5), 0, (0.0, -0.03)), 0);
		assert_eq!(step_level(&world, (2.5, 2.5), 0, (-0.03, 0.0)), 0);
	}
}

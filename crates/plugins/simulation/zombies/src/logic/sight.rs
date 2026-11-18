//! What a zombie notices by sight (spec `sim/client-rates.md` Z7, S1 to S8; ledger `sim.zombies.senses.002`).
//!
//! A zombie notices a player at once, on the first update it can, when the player is inside the cone in front of it, the line
//! between them is clear and the zombie's own roll is under the share of zombies that notice at that distance. Standing, sneaking
//! and walking players are noticed alike by sight (S8); the day, the night and god mode make no difference (S4, S5).

use pz_actors::placement::{Facing, Position};
use pz_vision::{LazyBlock, LineOptions, line_between};
use pz_world::{SquareArea, SquarePos, WorldView};

use crate::logic::tunables::SightTunables;

/// The share of zombies of sight statistic `stat` (1 eagle, 2 normal, 3 poor) that notice a player `distance` squares away
/// inside their cone: the line through the measured points (S2, S8).
pub fn notice_share(
	tunables: &SightTunables,
	stat: u8,
	distance: f64,
) -> f64 {
	let points = &tunables.notice_share_by_stat[usize::from(stat.clamp(1, 3) - 1)];
	let (Some(first), Some(last)) = (points.first(), points.last()) else {
		return 0.0;
	};
	if distance <= first.0 {
		return first.1;
	}
	if distance >= last.0 {
		return last.1;
	}
	points
		.windows(2)
		.find(|pair| distance <= pair[1].0)
		.map_or(0.0, |pair| share_between(pair[0], pair[1], distance))
}

fn share_between(
	near: (f64, f64),
	far: (f64, f64),
	distance: f64,
) -> f64 {
	let along = (distance - near.0) / (far.0 - near.0);
	near.1 + (far.1 - near.1) * along
}

/// Whether `distance` is past the farthest a zombie of sight statistic `stat` notices a standing player (ZC-RUN-3b); no cut-off, never past it.
pub fn beyond_cutoff(
	tunables: &SightTunables,
	stat: u8,
	distance: f64,
) -> bool {
	tunables.notice_cutoff_by_stat[usize::from(stat.clamp(1, 3) - 1)]
		.is_some_and(|farthest| distance > farthest)
}

/// Whether the player is inside the zombie's cone: its direction is at most the half angle from the zombie's facing (S1, S6).
pub fn inside_cone(
	tunables: &SightTunables,
	zombie: Position,
	facing: Facing,
	player: Position,
) -> bool {
	let (dx, dy) = (player.x - zombie.x, player.y - zombie.y);
	if dx == 0.0 && dy == 0.0 {
		return true;
	}
	facing.degrees_off(dx, dy) <= tunables.cone_half_angle_degrees
}

/// The farthest distance at which any zombie of any statistic could notice: the last point of the longest line.
pub fn farthest_notice_distance(tunables: &SightTunables) -> f64 {
	tunables
		.notice_share_by_stat
		.iter()
		.filter_map(|points| points.iter().rev().find(|point| point.1 > 0.0))
		.map(|point| point.0)
		.fold(0.0, f64::max)
}

/// Whether the line between two positions on one level is clear for sight, read over the server's rule (S3a: a diagonal step is
/// tested from the target's side only).
pub fn line_is_clear(
	world: &dyn WorldView,
	from: Position,
	to: Position,
) -> bool {
	if from.level != to.level {
		return false;
	}
	let (from_x, from_y, level) = from.square();
	let (to_x, to_y, _) = to.square();
	let margin = 1;
	let area = SquareArea::new(
		(from_x.min(to_x) - margin, from_y.min(to_y) - margin),
		(from_x.max(to_x) + margin + 1, from_y.max(to_y) + margin + 1),
	);
	let block = LazyBlock::new(world, area, level..=level);
	let options = LineOptions {
		ignore_doors: false,
		diagonal: pz_vision::DiagonalTest::TargetSideOnly,
	};
	!line_between(&block, (to_x, to_y), (from_x, from_y), level, options).is_blocked()
}

/// The rolls of a zombie that decide whether it notices a player: one inside its cone, one outside.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NoticeRolls {
	/// For a player inside the cone: it notices when the roll is under the share at that distance.
	pub inside_cone: f64,
	/// For a player outside the cone.
	pub outside_cone: f64,
}

/// Whether a zombie notices a player: inside the cone, near enough for its roll, or, outside the cone, one of the few that do; with a
/// clear line either way.
pub fn zombie_notices(
	tunables: &SightTunables,
	world: &dyn WorldView,
	zombie: Position,
	facing: Facing,
	stat: u8,
	rolls: NoticeRolls,
	player: Position,
) -> bool {
	if zombie.level != player.level {
		return false;
	}
	let distance = zombie.flat_distance_to(player);
	let share = if inside_cone(tunables, zombie, facing, player) {
		if beyond_cutoff(tunables, stat, distance) {
			return false;
		}
		(notice_share(tunables, stat, distance), rolls.inside_cone)
	} else if distance <= tunables.outside_cone_range {
		(tunables.outside_cone_share, rolls.outside_cone)
	} else {
		return false;
	};
	share.1 < share.0 && line_is_clear(world, zombie, player)
}

/// The square of a position as the world names it.
pub fn square_of(position: Position) -> SquarePos {
	let (x, y, level) = position.square();
	SquarePos::new(x, y, level)
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_world::fake::{FlatObject, FlatWorld, flat_catalog};

	fn rolls(inside_cone: f64) -> NoticeRolls {
		NoticeRolls {
			inside_cone,
			outside_cone: 0.9,
		}
	}

	fn here(
		x: f64,
		y: f64,
	) -> Position {
		Position {
			x,
			y,
			level: 0,
		}
	}

	// spec: client-rates S2: 174 of 180 zombies of normal sight within 10 squares, a quarter at 15, 1 of 20 at 22, none at 30.
	#[test]
	fn the_share_follows_the_measured_cells() {
		let tunables = SightTunables::default();
		assert_eq!(notice_share(&tunables, 2, 3.0), 0.967);
		assert_eq!(notice_share(&tunables, 2, 10.0), 0.967);
		assert!((notice_share(&tunables, 2, 15.0) - 0.25).abs() < 1e-12);
		assert!((notice_share(&tunables, 2, 22.0) - 0.05).abs() < 1e-12);
		assert_eq!(notice_share(&tunables, 2, 30.0), 0.0);
		assert_eq!(notice_share(&tunables, 2, 80.0), 0.0);
	}

	// spec: client-rates S8: poor sight is sure to 6 squares and 1 of 20 at 10; eagle sight 13 of 20 at 15.
	#[test]
	fn the_sight_statistic_moves_the_distance_law() {
		let tunables = SightTunables::default();
		assert_eq!(notice_share(&tunables, 3, 6.0), 1.0);
		assert!((notice_share(&tunables, 3, 10.0) - 0.05).abs() < 1e-12);
		assert_eq!(notice_share(&tunables, 3, 15.0), 0.0);
		assert!((notice_share(&tunables, 1, 15.0) - 0.65).abs() < 1e-12);
		assert!((notice_share(&tunables, 1, 30.0) - 0.15).abs() < 1e-12);
	}

	// spec: client-rates S6: 110 degrees off is inside the cone, 120 is outside.
	#[test]
	fn the_cone_edge_lies_between_110_and_120_degrees() {
		let tunables = SightTunables::default();
		let zombie = here(0.0, 0.0);
		let facing = Facing::along(1.0, 0.0);
		let at = |degrees: f64| {
			let angle = degrees.to_radians();
			inside_cone(&tunables, zombie, facing, here(6.0 * angle.cos(), 6.0 * angle.sin()))
		};
		assert!(at(0.0) && at(70.0) && at(110.0) && at(-110.0));
		assert!(!at(120.0) && !at(180.0) && !at(-120.0));
	}

	// spec: vision V12: a wall between the zombie and the player blocks the line.
	#[test]
	fn a_wall_blocks_the_line_and_open_ground_does_not() {
		let tunables = SightTunables::default();
		let mut world =
			FlatWorld::new(flat_catalog(&[("floor", &[], &[]), ("wall", &["solid"], &[])]));
		for x in 0..12 {
			world = world.with_square((x, 5, 0), &[FlatObject::plain("floor")]);
		}
		let zombie = here(1.5, 5.5);
		let player = here(9.5, 5.5);
		let facing = Facing::along(1.0, 0.0);
		assert!(zombie_notices(&tunables, &world, zombie, facing, 2, rolls(0.5), player));
		let mut walled =
			FlatWorld::new(flat_catalog(&[("floor", &[], &[]), ("wall", &["solid"], &[])]));
		for x in 0..12 {
			let object = if x == 5 {
				"wall"
			} else {
				"floor"
			};
			walled = walled.with_square((x, 5, 0), &[FlatObject::plain(object)]);
		}
		assert!(!zombie_notices(&tunables, &walled, zombie, facing, 2, rolls(0.5), player));
	}

	// spec: client-rates S3: a roll over the share never notices, however long the zombie looks.
	#[test]
	fn a_zombie_whose_roll_is_over_the_share_does_not_notice_far_away() {
		let tunables = SightTunables::default();
		let mut world = FlatWorld::new(flat_catalog(&[("floor", &[], &[])]));
		for x in 0..20 {
			world = world.with_square((x, 5, 0), &[FlatObject::plain("floor")]);
		}
		let facing = Facing::along(1.0, 0.0);
		let (zombie, player) = (here(1.5, 5.5), here(16.5, 5.5)); // 15 squares: a share of 0.25
		assert!(zombie_notices(&tunables, &world, zombie, facing, 2, rolls(0.2), player));
		assert!(!zombie_notices(&tunables, &world, zombie, facing, 2, rolls(0.3), player));
	}

	// spec: zombie-catalogue ZC-RUN-3b: eagle sight (option 1) notices at 16 squares and never at 20; poor sight (option 3) at 8 and never at 10; normal sight has no cut-off.
	#[test]
	fn the_measured_cutoffs_stop_noticing_beyond_16_and_8_squares() {
		let tunables = SightTunables::default();
		let mut world = FlatWorld::new(flat_catalog(&[("floor", &[], &[])]));
		for x in 0..40 {
			world = world.with_square((x, 5, 0), &[FlatObject::plain("floor")]);
		}
		let facing = Facing::along(1.0, 0.0);
		let sees = |stat, distance: f64| {
			zombie_notices(
				&tunables,
				&world,
				here(1.5, 5.5),
				facing,
				stat,
				rolls(0.0),
				here(1.5 + distance, 5.5),
			)
		};
		assert!(sees(1, 16.0) && !sees(1, 20.0) && !sees(1, 30.0));
		assert!(sees(3, 5.5) && !sees(3, 10.0));
		assert!(sees(2, 14.0));
	}

	// spec: client-rates S1: about 11 percent of the zombies facing away notice within 22 squares and none at 30.
	#[test]
	fn a_few_zombies_notice_a_player_behind_them() {
		let tunables = SightTunables::default();
		let mut world = FlatWorld::new(flat_catalog(&[("floor", &[], &[])]));
		for x in 0..40 {
			world = world.with_square((x, 5, 0), &[FlatObject::plain("floor")]);
		}
		let facing_away = Facing::along(-1.0, 0.0);
		let (zombie, player) = (here(10.5, 5.5), here(16.5, 5.5));
		let rolls = |outside_cone| NoticeRolls {
			inside_cone: 0.0,
			outside_cone,
		};
		assert!(zombie_notices(&tunables, &world, zombie, facing_away, 2, rolls(0.1), player));
		assert!(!zombie_notices(&tunables, &world, zombie, facing_away, 2, rolls(0.12), player));
		let far = here(38.5, 5.5);
		assert!(!zombie_notices(&tunables, &world, zombie, facing_away, 2, rolls(0.0), far));
	}
}

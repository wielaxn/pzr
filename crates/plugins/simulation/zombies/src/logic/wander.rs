//! How an idle zombie wanders (spec `sim/zombie-catalogue.md` ZC21; ledger `zombie.state.wander.001`).
//!
//! Every 400 to 1,000 units (1.5 times longer when it is not raining) a zombie that has nothing to do picks a square within 4 squares to the west
//! or north and 3 to the east or south of its own, and walks there when the square is free. Every number is source only until a stock run
//! confirms it (ZC-RUN-3).

use pz_core::{TickRate, WorldRng};
use pz_world::{SquarePos, WorldView};

use crate::logic::mind::{Goal, Mind, Phase};
use crate::logic::tunables::WanderTunables;

/// How many ticks a zombie waits before its next wander: a whole number of units drawn evenly from the interval, made longer by the dry weather
/// factor.
pub fn draw_wait_ticks(
	tunables: &WanderTunables,
	rate: TickRate,
	rng: &mut WorldRng,
) -> u64 {
	let (shortest, longest) = tunables.interval_units;
	let span = u64::from(longest.saturating_sub(shortest)) + 1;
	let units = f64::from(shortest) + rng.below(span) as f64;
	let seconds = units * tunables.unit_seconds * tunables.dry_weather_factor;
	(seconds * f64::from(rate.per_second())).round() as u64
}

/// The square the zombie picks: each direction is drawn evenly over the reach, the squares west and north counting 4 and those east and south 3.
pub fn pick_square(
	tunables: &WanderTunables,
	from: SquarePos,
	rng: &mut WorldRng,
) -> SquarePos {
	let reach = |rng: &mut WorldRng| {
		let span = (tunables.reach_west_north + tunables.reach_east_south + 1) as u64;
		rng.below(span) as i32 - tunables.reach_west_north
	};
	let (dx, dy) = (reach(rng), reach(rng));
	SquarePos::new(from.x + dx, from.y + dy, from.z)
}

/// Whether a zombie can wander to `square`: it is not its own, it exists and nothing solid stands on it.
pub fn is_free_to_wander_to(
	world: &dyn WorldView,
	own: SquarePos,
	square: SquarePos,
) -> bool {
	square != own && pz_nav::collision::square_is_free(world, square)
}

/// Sends a free zombie walking to `square`: it wants that spot and asks for a route on its next turn.
pub fn set_off(
	mind: &mut Mind,
	square: SquarePos,
) {
	mind.goal = Goal::Spot {
		x: square.x,
		y: square.y,
		level: square.z,
	};
	mind.phase = Phase::Walking;
	mind.route = None;
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_core::CLIENT_TICK_RATE;
	use pz_world::fake::{FlatObject, FlatWorld, flat_catalog_with_types};

	fn open_ground() -> FlatWorld {
		let mut flat = FlatWorld::new(flat_catalog_with_types(&[
			("floor", None, &["solidfloor"], &[]),
			("crate", None, &["solid"], &[]),
		]));
		for y in 0..10 {
			for x in 0..10 {
				flat = flat.with_square((x, y, 0), &[FlatObject::plain("floor")]);
			}
		}
		flat.with_square((5, 5, 0), &[FlatObject::plain("floor"), FlatObject::plain("crate")])
	}

	// spec ZC21: the wait is 400 to 1,000 units of 1/30 s, 1.5 times longer when dry: 20 to 50 s, which is 1,200 to 3,000 ticks at 60 a second.
	#[test]
	fn the_wait_is_the_interval_made_longer_by_the_dry_factor() {
		let tunables = WanderTunables::default();
		let mut rng = WorldRng::from_seed(3);
		let waits: Vec<u64> =
			(0..2000).map(|_| draw_wait_ticks(&tunables, CLIENT_TICK_RATE, &mut rng)).collect();
		assert!(waits.iter().all(|wait| (1200..=3000).contains(wait)));
		assert!(waits.iter().any(|wait| *wait < 1300) && waits.iter().any(|wait| *wait > 2900));
	}

	// spec ZC21: the pick is within 4 squares to the west or north and 3 to the east or south, every offset reachable.
	#[test]
	fn the_pick_stays_inside_the_reach_and_reaches_all_of_it() {
		let tunables = WanderTunables::default();
		let mut rng = WorldRng::from_seed(5);
		let from = SquarePos::new(100, 200, 0);
		let mut offsets = std::collections::BTreeSet::new();
		for _ in 0..4000 {
			let pick = pick_square(&tunables, from, &mut rng);
			assert!((-4..=3).contains(&(pick.x - from.x)) && (-4..=3).contains(&(pick.y - from.y)));
			offsets.insert((pick.x - from.x, pick.y - from.y));
		}
		assert_eq!(offsets.len(), 64);
	}

	// spec ZC21: it walks only to a free square.
	#[test]
	fn a_solid_square_a_missing_square_and_its_own_are_not_free_to_wander_to() {
		let world = open_ground();
		let own = SquarePos::new(4, 4, 0);
		assert!(is_free_to_wander_to(&world, own, SquarePos::new(3, 4, 0)));
		assert!(!is_free_to_wander_to(&world, own, SquarePos::new(5, 5, 0)));
		assert!(!is_free_to_wander_to(&world, own, SquarePos::new(30, 4, 0)));
		assert!(!is_free_to_wander_to(&world, own, own));
	}
}

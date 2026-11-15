//! Movement stage: a sprint into a wall it faces throws the player down (player-collision PK8; player-traversal TF16).

use pz_actors::LocalPlayer;
use pz_actors::placement::Facing;
use pz_collision::{Side, WallHitInputs, wall_fall};
use pz_entities::hecs::Entity;
use pz_entities::{In, Out, Query, Res, Time};

use crate::ecs::components::Locomotion;
use crate::ecs::handoffs::{StepOutcomes, WallHits};
use crate::logic::gait::Gait;

/// PK8: after a hit the trigger is off for this many update-units, a unit being a thirtieth of a second.
const NO_SECOND_HIT_UNITS: f64 = pz_collision::logic::wall_hit::NO_SECOND_FALL_UNITS;
const UNITS_PER_SECOND: f64 = 30.0;

/// How near a facing angle must be to a cardinal direction to count as exactly it (the single-precision direction of a key pair).
const CARDINAL_REACH: f64 = 1e-3;

/// For each player whose step this tick ran into a wall (or a shut door) on the one side it faces exactly while sprinting, and that has
/// not been thrown down in the last 70 units: the hit is handed on to the animation plugin, which starts the collision state.
pub fn player_wall_hit(
	outcomes: In<StepOutcomes>,
	time: Res<Time>,
	mut hits: Out<WallHits>,
	mut players: Query<(Entity, &mut Locomotion, &Facing, &LocalPlayer)>,
) {
	for (entity, locomotion, facing, _) in players.iter() {
		locomotion.wall_hit_units_left =
			(locomotion.wall_hit_units_left - time.delta() * UNITS_PER_SECOND).max(0.0);
		let Some((_, outcome)) = outcomes.0.iter().find(|(asked, _)| *asked == entity) else {
			continue;
		};
		let inputs = WallHitInputs {
			sprinting: locomotion.gait == Some(Gait::Sprint),
			collided: outcome.collided,
			blocker: outcome.blocker,
			facing: cardinal_side(facing.0),
			vaulting: locomotion.vault.is_some(),
			recently_fell: locomotion.wall_hit_units_left > 0.0,
		};
		if let Some(side) = wall_fall(&inputs) {
			locomotion.wall_hit_units_left = NO_SECOND_HIT_UNITS;
			hits.0.push((entity, side));
		}
	}
}

/// The side a facing angle points at exactly, if it points at one.
fn cardinal_side(angle: f64) -> Option<Side> {
	[Side::North, Side::South, Side::West, Side::East].into_iter().find(|side| {
		let apart = (angle - side.facing_angle()).rem_euclid(std::f64::consts::TAU);
		apart.min(std::f64::consts::TAU - apart) < CARDINAL_REACH
	})
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_facing_is_a_side_only_when_it_is_exactly_a_cardinal_direction() {
		assert_eq!(cardinal_side(std::f64::consts::FRAC_PI_2), Some(Side::South));
		assert_eq!(cardinal_side(-std::f64::consts::FRAC_PI_2 + 0.0004), Some(Side::North));
		assert_eq!(cardinal_side(std::f64::consts::PI + 0.0001), Some(Side::West));
		assert_eq!(cardinal_side(0.0), Some(Side::East));
		assert_eq!(cardinal_side(std::f64::consts::FRAC_PI_4), None);
	}
}

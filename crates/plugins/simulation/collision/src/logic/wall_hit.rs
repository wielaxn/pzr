//! When a sprint into a wall throws the player down (spec player-collision PK8; client-rates O4).
//!
//! The rule only decides that the fall starts. The fall itself (movement disabled, the player thrown back about 1.07 tile, 77 updates
//! down and 113 getting up) belongs to the state machine of a later slice, which reads [`wall_fall`].

use crate::types::{Blocker, Side, WallHitInputs};

/// PK8: after a fall the trigger is off for this many update-units (70 of a thirtieth of a second).
pub const NO_SECOND_FALL_UNITS: f64 = 70.0;

/// PK8: the side the player hit, when a sprint into a wall or a shut door that it faces exactly makes it fall. Walking and running
/// never fall, and neither does a sprint into furniture, a window or a fence.
pub fn wall_fall(inputs: &WallHitInputs) -> Option<Side> {
	if !inputs.sprinting || inputs.vaulting || inputs.recently_fell {
		return None;
	}
	if !matches!(inputs.blocker, Some(Blocker::Wall | Blocker::ClosedDoor)) {
		return None;
	}
	let side = inputs.facing?;
	let only_that_side = inputs.collided.has(side)
		&& [Side::North, Side::South, Side::West, Side::East]
			.into_iter()
			.filter(|other| inputs.collided.has(*other))
			.count()
			== 1;
	only_that_side.then_some(side)
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::types::CollidedSides;

	fn east_wall() -> WallHitInputs {
		WallHitInputs {
			sprinting: true,
			collided: CollidedSides {
				east: true,
				..CollidedSides::default()
			},
			blocker: Some(Blocker::Wall),
			facing: Some(Side::East),
			vaulting: false,
			recently_fell: false,
		}
	}

	#[test]
	fn a_sprint_into_a_wall_it_faces_makes_the_player_fall() {
		assert_eq!(wall_fall(&east_wall()), Some(Side::East));
		let door = WallHitInputs {
			blocker: Some(Blocker::ClosedDoor),
			..east_wall()
		};
		assert_eq!(wall_fall(&door), Some(Side::East));
	}

	#[test]
	fn walking_furniture_and_a_diagonal_facing_do_not() {
		let walking = WallHitInputs {
			sprinting: false,
			..east_wall()
		};
		assert_eq!(wall_fall(&walking), None);
		let furniture = WallHitInputs {
			blocker: Some(Blocker::Square),
			..east_wall()
		};
		assert_eq!(wall_fall(&furniture), None);
		let slanting = WallHitInputs {
			facing: None,
			..east_wall()
		};
		assert_eq!(wall_fall(&slanting), None);
		let other_side = WallHitInputs {
			facing: Some(Side::South),
			..east_wall()
		};
		assert_eq!(wall_fall(&other_side), None);
	}

	#[test]
	fn a_second_fall_waits_and_a_vault_does_not_fall() {
		let again = WallHitInputs {
			recently_fell: true,
			..east_wall()
		};
		assert_eq!(wall_fall(&again), None);
		let vaulting = WallHitInputs {
			vaulting: true,
			..east_wall()
		};
		assert_eq!(wall_fall(&vaulting), None);
	}
}

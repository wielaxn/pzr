//! Zombies stage: the places the walking zombies got to are written to them.

use pz_actors::placement::{Facing, Position};
use pz_entities::{In, Query};

use crate::ecs::handoffs::FollowOutcome;

/// Moves and turns the zombies that walked.
pub fn apply_moves(
	outcome: In<FollowOutcome>,
	mut zombies: Query<(&mut Position, &mut Facing)>,
) {
	let mut view = zombies.view();
	for step in &outcome.moves {
		if let Some((position, facing)) = view.get_mut(step.zombie) {
			*position = step.position;
			*facing = step.facing;
		}
	}
}

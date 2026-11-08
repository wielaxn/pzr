//! Zombies stage: the goal changes are written into the zombies' minds.

use pz_entities::{In, Query};

use crate::ecs::handoffs::{GoalChange, GoalChanges};
use crate::logic::mind::Mind;
use crate::logic::perceive::{take_hearing, take_notice};

/// A zombie that noticed a player follows them; one that heard a sound begins its reaction.
pub fn apply_goal_changes(
	changes: In<GoalChanges>,
	mut minds: Query<&mut Mind>,
) {
	let mut view = minds.view();
	for (zombie, change) in &changes.0 {
		let Some(mind) = view.get_mut(*zombie) else {
			continue;
		};
		match change {
			GoalChange::Notice(player) => take_notice(mind, *player),
			GoalChange::Hear(heard) => take_hearing(mind, *heard),
		}
	}
}

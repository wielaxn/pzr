//! Animation stage: a player's traversal state is entered and left (player-traversal TV5, TV16, TV31; player-states PS15).

use pz_actors::LocalPlayer;
use pz_entities::{In, Query};
use pz_player::{Locomotion, Separation};

use crate::ecs::handoffs::ActionStateChanges;
use crate::logic::traversal::change_state;
use crate::logic::traversal::state_effects::{
	ignores_movement, is_climbing, is_get_up, is_hit_reaction, is_lying_down, is_not_collidable,
};

type StateParts<'a> = (
	&'a mut crate::ecs::components::animation_variables::AnimationVariables,
	&'a mut Locomotion,
	&'a mut Separation,
	&'a LocalPlayer,
);

/// For each player whose action state changed: the variables of the state left are cleared and those of the state entered are set, the
/// keys stop moving the player while the state ignores movement, a climbing player does not fall, and the player is not collidable in a state that says so. It runs after
/// the machine and before the nodes are chosen, so the nodes of the new state see the variables the state sets.
pub fn apply_traversal_states(
	changes: In<ActionStateChanges>,
	mut players: Query<StateParts<'_>>,
) {
	for change in &changes.0 {
		let Some((from, to)) = &change.state else {
			continue;
		};
		let mut view = players.view();
		let Some((variables, locomotion, separation, _)) = view.get_mut(change.actor) else {
			continue;
		};
		change_state(from, to, locomotion.held, variables);
		locomotion.movement_ignored = ignores_movement(to);
		locomotion.lying_down = is_lying_down(to);
		locomotion.clip_driven = is_get_up(to);
		locomotion.climbing = is_climbing(to);
		separation.pushable = !is_hit_reaction(to);
		if is_not_collidable(from) || is_not_collidable(to) {
			separation.solid = !is_not_collidable(to);
		}
	}
}

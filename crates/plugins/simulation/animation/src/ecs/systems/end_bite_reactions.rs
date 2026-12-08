//! Animation stage: the bite reaction ends with its state (spec player-states PS11).

use pz_actors::LocalPlayer;
use pz_entities::Query;

use crate::ecs::components::action_machine::ActionMachine;
use crate::ecs::components::animation_variables::AnimationVariables;
use crate::logic::bite_reaction::finish_bite_reaction_if_over;

/// Clears the reaction variables of a player whose machine has left the hit-reaction states.
pub fn end_bite_reactions(
	mut players: Query<(&mut AnimationVariables, &ActionMachine, &LocalPlayer)>
) {
	for (variables, machine, _) in players.iter() {
		finish_bite_reaction_if_over(variables, &machine.0.current);
	}
}

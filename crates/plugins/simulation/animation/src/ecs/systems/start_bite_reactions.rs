//! Animation stage: a bite that landed on the played character sets its bite reaction before the machine runs (spec player-danger DG2, DG9;
//! player-states PS11).

use pz_actors::{BitesTaken, LocalPlayer};
use pz_entities::{Query, ResMut};

use crate::ecs::components::animation_variables::AnimationVariables;
use crate::logic::bite_reaction::start_bite_reaction;

/// Takes the bites of the tick and sets the reaction variables of the played character they landed on; the machine then enters the
/// `hitreaction-bite` state by its data.
pub fn start_bite_reactions(
	mut bites: ResMut<BitesTaken>,
	mut players: Query<(&mut AnimationVariables, &LocalPlayer)>,
) {
	let mut view = players.view();
	for bite in bites.take_all() {
		if let Some((variables, _)) = view.get_mut(bite.victim) {
			start_bite_reaction(variables, bite.side, bite.from_crawler);
		}
	}
}

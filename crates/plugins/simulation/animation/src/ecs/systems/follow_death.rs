//! Animation stage: the dead player's animation variable is set before the machine runs, so the machine plays the fall and lies down by its
//! data (spec player-danger DG14, player-states PS21).

use pz_actors::LocalPlayer;
use pz_actors::body_health::body_state::BodyHealth;
use pz_entities::Query;

use crate::ecs::components::animation_variables::AnimationVariables;

/// The flag the machine's transitions read for a dead character.
const DEAD: &str = "bDead";

pub fn follow_death(mut players: Query<(&mut AnimationVariables, &BodyHealth, &LocalPlayer)>) {
	for (variables, body, _) in players.iter() {
		if body.death.dead != variables.flag(DEAD) {
			variables.set_flag(DEAD, body.death.dead);
		}
	}
}

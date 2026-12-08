//! Animation stage: a dead player whose machine has reached the on-ground state lies on the floor, so its death call may run (spec player-death
//! PE1, PE5; player-danger DG14).

use pz_actors::LocalPlayer;
use pz_actors::body_health::body_state::BodyHealth;
use pz_entities::Query;

use crate::ecs::components::action_machine::ActionMachine;

/// The state the death animation ends in.
const ON_THE_GROUND: &str = "onground";

pub fn lie_the_dead(mut players: Query<(&ActionMachine, &mut BodyHealth, &LocalPlayer)>) {
	for (machine, body, _) in players.iter() {
		if body.death.dead && machine.0.current == ON_THE_GROUND {
			body.death.lying = true;
		}
	}
}

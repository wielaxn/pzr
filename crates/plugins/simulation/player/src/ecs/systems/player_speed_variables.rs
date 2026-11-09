//! Movement stage: the body's walk and run variables times the factors of the surroundings (PL-V4, PL-V5, PL-V9).

use pz_actors::LocalPlayer;
use pz_actors::logic::movement::{Movement, SpeedVariables};
use pz_entities::Query;

use crate::ecs::components::{AdjustedVariables, GroundUnderfoot};
use crate::logic::variables::{WalkRun, adjusted_variables};

pub fn player_speed_variables(
	mut players: Query<(&Movement, &GroundUnderfoot, &mut AdjustedVariables, &LocalPlayer)>
) {
	for (movement, ground, adjusted, _) in players.iter() {
		let body = WalkRun {
			walk: movement.variables.walk,
			run: movement.variables.run,
		};
		let seen = adjusted_variables(body, &ground.0);
		adjusted.0 = SpeedVariables {
			walk: seen.walk,
			run: seen.run,
			..movement.variables
		};
	}
}

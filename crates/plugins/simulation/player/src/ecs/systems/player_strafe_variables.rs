//! Movement stage: the variables the strafe clips read while the player aims (PL-A2, PL-A3).

use pz_actors::logic::perks::Perk;
use pz_actors::{LocalPlayer, Skills};
use pz_entities::hecs::Entity;
use pz_entities::{In, Query};

use crate::ecs::components::{AdjustedVariables, BodyTurn, StrafeVariables};
use crate::ecs::handoffs::{Aims, MoveIntents};
use crate::logic::strafe::{strafe_deltas, strafe_speed_variable};

type StrafeParts<'a> = (
	Entity,
	&'a Skills,
	&'a AdjustedVariables,
	&'a BodyTurn,
	&'a mut StrafeVariables,
	&'a LocalPlayer,
);

/// While the player aims it strafes: `isStrafing`, the strafe variable from the Nimble level and the walk variable (the run variable with the
/// run key down), and the move direction in the body's frame (`DeltaX`, `DeltaY`). Without an aim the strafe and the move direction are off and
/// the strafe variable keeps its last value (AIM-S2).
pub fn player_strafe_variables(
	intents: In<MoveIntents>,
	aims: In<Aims>,
	mut players: Query<StrafeParts<'_>>,
) {
	for (entity, skills, variables, body, strafe, _) in players.iter() {
		if aims.of(entity).is_none() {
			strafe.stop_strafing();
			continue;
		}
		let intent =
			intents.0.iter().find(|(asked, _)| *asked == entity).map(|(_, intent)| *intent);
		let speed_variable = match intent {
			Some(intent) if intent.run_down => variables.0.run,
			_ => variables.0.walk,
		};
		let (delta_x, delta_y) = intent
			.and_then(|intent| intent.direction)
			.map_or((0.0, 0.0), |direction| strafe_deltas(direction, body.0.angle));
		*strafe = StrafeVariables {
			strafing: true,
			speed: strafe_speed_variable(skills.level(Perk::Nimble), speed_variable),
			delta_x,
			delta_y,
		};
	}
}

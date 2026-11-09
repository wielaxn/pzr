//! Movement stage: the aim input becomes the aiming flag and the facing the mouse point gives (PL-A1, PL-T1, PL-T5).

use pz_actors::LocalPlayer;
use pz_actors::placement::Position;
use pz_entities::hecs::Entity;
use pz_entities::{Out, Query, Res};

use crate::ecs::components::Aiming;
use crate::ecs::handoffs::{Aim, Aims};
use crate::ecs::resources::aim_rules::AimRules;
use crate::ecs::resources::player_aim::PlayerAim;
use crate::logic::aiming::aim_facing;

/// A player aims while the aim input is held (and, if the aim rules ask for it, a weapon is). The input the host gives is already the camera's
/// (the right button counts after 0.15 s, the aim key at once, a press an interface window took is not held). Not built: the states that
/// stop aiming (a bump fall, picking up or putting down a body, farming: AIM-A3) and the attack animations that set it (AIM-A5), which need
/// the state machine of a later slice of the player plugin. The facing is the direction from the player's place to the mouse point; the aim of the tick is handed to the systems after it.
pub fn player_aim(
	input: Res<PlayerAim>,
	rules: Res<AimRules>,
	mut aims: Out<Aims>,
	mut players: Query<(Entity, &Position, &mut Aiming, &LocalPlayer)>,
) {
	let aim_on = rules.aims(input.held, input.armed);
	for (entity, position, aiming, _) in players.iter() {
		aiming.0 = aim_on;
		if aim_on {
			let facing = input.point.and_then(|point| aim_facing((position.x, position.y), point));
			aims.0.push((
				entity,
				Aim {
					facing,
				},
			));
		}
	}
}

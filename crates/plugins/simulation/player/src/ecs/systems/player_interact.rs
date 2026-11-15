//! Movement stage: the interact key's sampler and decision (player-interaction PI1 to PI5, world-interaction WI1, WI2).
//!
//! Once an update the key is sampled with the time an update covers; at the update the sampler asks for a decision the squares round the player are
//! looked at and what they hold becomes a request for the host: a door to toggle, a window to open, shut or climb through, or the event of a key that found
//! nothing.

use pz_actors::placement::{Facing, Position};
use pz_actors::LocalPlayer;
use pz_entities::hecs::Entity;
use pz_entities::{Query, Res, ResMut, Time};
use pz_world::{SquarePos, Terrain};

use crate::ecs::components::Locomotion;
use crate::ecs::resources::context_requests::{ContextRequest, ContextRequests};
use crate::ecs::resources::interact_key::InteractKey;
use crate::ecs::resources::keys::PlayerKeys;
use crate::logic::interact::{decide, InteractInputs};
use crate::types::{Facing8, Held, InteractResult};

/// One local player's interact key per update. A player whose movement is blocked (a climb, a vault) makes no decision: the press stays pending and is
/// decided at the first update that is free (PI2).
pub fn player_interact(
	keys: Res<PlayerKeys>,
	time: Res<Time>,
	terrain: Option<Res<Terrain>>,
	mut key: ResMut<InteractKey>,
	mut requests: ResMut<ContextRequests>,
	mut players: Query<(Entity, &Position, &Facing, &Locomotion, &LocalPlayer)>,
) {
	for (player, position, facing, locomotion, _) in players.iter() {
		// pzr:dev D511 the key's timer adds the fixed update interval (a sixtieth of a second), where the original adds the real time of each frame, so a slow frame does not shorten a hold in updates here
		let Some(held) = key.0.sample(keys.interact, time.delta()) else {
			continue;
		};
		// pzr:dev D513 a decision is refused only while the movement is blocked; the original also refuses while a text box has focus, a script ignores the key, the player sits, a vehicle part can be used, a body is picked up, and it keeps the running action to start again after the interact action
		if locomotion.movement_ignored || locomotion.vault.is_some() {
			key.0.found_nothing(keys.interact);
			continue;
		}
		let found = terrain.as_ref().and_then(|terrain| {
			let world = terrain.view();
			decide(&*world, &inputs_of(position, facing, held, keys.interact_shift))
		});
		match found.map(|found| found.result) {
			Some(InteractResult::ToggleDoor {
				square,
				index,
			}) => {
				requests.0.push(ContextRequest::ToggleDoor {
					player,
					square,
					index,
				});
				key.0.performed();
			}
			Some(InteractResult::Window {
				context,
				square,
				index,
			}) => {
				requests.0.push(ContextRequest::Window {
					player,
					context,
					square,
					index,
				});
				key.0.performed();
			}
			None => {
				requests.0.push(ContextRequest::ContextKey {
					player,
					milliseconds: held.milliseconds(),
				});
				key.0.found_nothing(keys.interact);
			}
		}
	}
}

fn inputs_of(
	position: &Position,
	facing: &Facing,
	held: Held,
	shift: bool,
) -> InteractInputs {
	let (column, row) = (position.x.floor(), position.y.floor());
	InteractInputs {
		square: SquarePos::new(column as i32, row as i32, position.level),
		fraction: (position.x - column, position.y - row),
		facing: Facing8::of_angle(facing.0),
		held,
		shift,
	}
}

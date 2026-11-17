//! Movement stage: the keys of the local player become a direction, the gait keys and the sneak flag (PL-I1, PL-I3). The player's
//! controls decide whether the sneak key toggles or is held.

use pz_actors::LocalPlayer;
use pz_entities::hecs::Entity;
use pz_entities::{Out, Query, Res, ResMut};

use crate::ecs::components::{Locomotion, PathFollow};
use crate::ecs::handoffs::{MoveIntent, MoveIntents};
use crate::ecs::resources::keys::PlayerKeys;
use crate::types::PlayerControls;

/// Each press of the sneak key flips the flag (or, with the sneak key a hold, the flag follows the key); the flag stays through every
/// gait. The direction is the one the four keys give.
pub fn player_input(
	mut keys: ResMut<PlayerKeys>,
	controls: Res<PlayerControls>,
	mut intents: Out<MoveIntents>,
	mut players: Query<(Entity, &mut Locomotion, Option<&PathFollow>, &LocalPlayer)>,
) {
	let presses = std::mem::take(&mut keys.sneak_presses);
	let run_presses = std::mem::take(&mut keys.run_presses);
	let sprint_presses = std::mem::take(&mut keys.sprint_presses);
	let by_keys = MoveIntent {
		direction: keys.moves.world_direction(),
		wanted_angle: keys.moves.wanted_angle(keys.run || keys.sprint),
		run_down: keys.run,
		sprint_down: keys.sprint,
		run_presses,
		sprint_presses,
	};
	for (entity, locomotion, follow, _) in players.iter() {
		locomotion.sneaking =
			sneaking_after(controls.sneak_toggles, locomotion.sneaking, &keys, presses);
		intents.0.push((entity, with_path_steer(by_keys, follow)));
	}
}

/// PL-P1: with no key giving a direction, the walk along a route gives it; the gait keys act as they do for the keys' own move.
fn with_path_steer(
	by_keys: MoveIntent,
	follow: Option<&PathFollow>,
) -> MoveIntent {
	let Some(steer) = follow.and_then(|follow| follow.steer) else {
		return by_keys;
	};
	if by_keys.direction.is_some() {
		return by_keys;
	}
	MoveIntent {
		direction: Some(steer.direction),
		wanted_angle: Some(steer.wanted_angle),
		..by_keys
	}
}

/// PL-I3: a press flips the flag; with the sneak key a hold the flag is the key's state at the tick.
fn sneaking_after(
	sneak_toggles: bool,
	sneaking: bool,
	keys: &PlayerKeys,
	presses: u32,
) -> bool {
	if sneak_toggles {
		return sneaking != (presses % 2 == 1);
	}
	keys.sneak
}

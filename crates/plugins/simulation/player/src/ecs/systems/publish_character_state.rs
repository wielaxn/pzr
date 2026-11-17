//! Movement stage: the player's aim, sneak and movement become the character's state the Lua reads (`isAiming`, `isSneaking`, `isPlayerMoving`,
//! `pressedMovement`) and the timed action's stop calls use (a run stops what a walk does not).

use pz_actors::{CharacterState, LocalPlayer};
use pz_entities::{Query, Res};

use crate::ecs::components::{Aiming, Locomotion};
use crate::ecs::resources::keys::PlayerKeys;
use crate::logic::gait::Gait;

/// Writes the flags of the player plugin into the character's [`CharacterState`] after the gait of the tick is known. The flags of sleep and death
/// are not the player plugin's to write.
pub fn publish_character_state(
	keys: Res<PlayerKeys>,
	mut players: Query<(&Aiming, &Locomotion, &mut CharacterState, &LocalPlayer)>,
) {
	for (aiming, locomotion, state, _) in players.iter() {
		state.aiming = aiming.0;
		state.sneaking = locomotion.sneaking;
		state.moving = locomotion.gait.is_some();
		state.running = matches!(locomotion.gait, Some(Gait::Run | Gait::Sprint));
		state.pressed_movement = keys.moves.world_direction().is_some();
	}
}

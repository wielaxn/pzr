//! Movement stage: the player's aim, sneak and movement become the character's state the Lua reads (`isAiming`, `isSneaking`, `isPlayerMoving`) and
//! the timed action's stop calls use (a run stops what a walk does not).

use pz_actors::{CharacterState, LocalPlayer};
use pz_entities::Query;

use crate::ecs::components::{Aiming, Locomotion};
use crate::logic::gait::Gait;

/// Writes the four flags of the player plugin into the character's [`CharacterState`] after the gait of the tick is known. The flags of sleep
/// and death are not the player plugin's to write.
pub fn publish_character_state(
	mut players: Query<(&Aiming, &Locomotion, &mut CharacterState, &LocalPlayer)>
) {
	for (aiming, locomotion, state, _) in players.iter() {
		state.aiming = aiming.0;
		state.sneaking = locomotion.sneaking;
		state.moving = locomotion.gait.is_some();
		state.running = matches!(locomotion.gait, Some(Gait::Run | Gait::Sprint));
	}
}

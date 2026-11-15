//! Animation stage: a vault ends with the climb state (player-traversal TV3, TV5).

use pz_actors::LocalPlayer;
use pz_entities::Query;
use pz_player::Locomotion;

use crate::ecs::components::action_machine::ActionMachine;
use crate::logic::traversal::state_effects::is_fence;

/// A player whose action state is not the vault is not vaulting: the move by the clips along the fence's axis ends when the machine leaves
/// the state, and a vault the machine did not enter is taken back.
pub fn end_vaults(mut players: Query<(&ActionMachine, &mut Locomotion, &LocalPlayer)>) {
	for (machine, locomotion, _) in players.iter() {
		if locomotion.vault.is_some() && !is_fence(&machine.0.current) {
			locomotion.vault = None;
		}
	}
}

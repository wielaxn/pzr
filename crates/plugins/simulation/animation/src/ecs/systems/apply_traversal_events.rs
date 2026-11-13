//! Animation stage: the node events that act on the player's movement and collision (player-traversal TV40).

use pz_actors::LocalPlayer;
use pz_entities::{In, Query};
use pz_player::{Locomotion, Separation};

use crate::ecs::handoffs::FiredEvents;
use crate::types::VariableValue;

/// The vault clip says whether the character is collidable again (at its half), with `true` or `false` as the parameter.
const SET_COLLIDABLE: &str = "SetCollidable";

/// The stumble of a sprint lands on the knees at a tenth of its clip (TV6): the sprint is switched off.
const VAULT_SPRINT_FALL_LANDED: &str = "VaultSprintFallLanded";

type EventParts<'a> = (&'a mut Locomotion, &'a mut Separation, &'a LocalPlayer);

/// `SetCollidable` makes the player solid to the others or not; `VaultSprintFallLanded` puts the sprint toggle off. The other node events
/// of the traversal (`FallenOnKnees`, `EventClimbLadderStop`) are announced and reported to the machine by `fire_node_events`; the knee
/// routine itself (hat, dirt, scratches, dropped items: player-traversal TF5) belongs to the body and inventory plugins.
pub fn apply_traversal_events(
	fired: In<FiredEvents>,
	mut players: Query<EventParts<'_>>,
) {
	for event in &fired.0 {
		let mut view = players.view();
		let Some((locomotion, separation, _)) = view.get_mut(event.actor) else {
			continue;
		};
		match event.name.as_str() {
			SET_COLLIDABLE => {
				separation.solid = VariableValue::Text(event.parameter.clone()).as_flag();
			}
			VAULT_SPRINT_FALL_LANDED => locomotion.toggles.switch_sprint_off(),
			_ => {}
		}
	}
}

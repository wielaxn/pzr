//! World stage: turns requests to change an object's state into recorded edits.

use pz_entities::ResMut;

use crate::ecs::resources::state_requests::StateRequests;
use crate::ecs::systems::apply_object_damage::damage_is_waiting;
use crate::logic::edit::{WorldCommands, WorldEdit};

/// Records one `ChangeObject` edit per request, in the order the requests were made. The rules that decide whether the change is
/// allowed (a key for a locked door, a plank on a window) run when the edit is applied.
pub fn record_state_changes(
	mut requests: ResMut<StateRequests>,
	mut commands: ResMut<WorldCommands>,
) {
	for request in requests.0.drain(..) {
		commands.record(WorldEdit::ChangeObject {
			pos: request.pos,
			index: request.index,
			change: request.change,
		});
	}
}

/// The system runs only when a request is waiting, or damage that may turn into one (a run condition is read once, at the start of the
/// stage, before the damage has been taken).
pub fn requests_are_waiting(resources: &pz_entities::Resources) -> bool {
	resources.read::<StateRequests>().is_some_and(|requests| !requests.0.is_empty())
		|| damage_is_waiting(resources)
}

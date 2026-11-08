//! Changing the world of an app the way the game does: a change of an object's state is a request, any other edit is recorded, and the
//! World stage's systems apply them in the next tick. The rules refusing an edit is an error of the case that made it.

use pz_entities::Runner;
use pz_world::StateChange;
use pz_world::ecs::resources::refused_edits::RefusedEdits;
use pz_world::ecs::resources::state_requests::{StateRequest, StateRequests};
use pz_world::edit::{WorldCommands, WorldEdit};
use pz_world::view::SquarePos;

/// Asks for the state of the object at `index` of the square `pos` to change.
pub fn request_change(
	runner: &Runner,
	pos: SquarePos,
	index: usize,
	change: StateChange,
) {
	let mut requests = runner.resources.write::<StateRequests>().expect("the state requests");
	requests.0.push(StateRequest {
		pos,
		index,
		change,
	});
}

/// Records an edit that is not a change of state; nothing sees it before the next tick.
pub fn record_edit(
	runner: &Runner,
	edit: WorldEdit,
) {
	runner.resources.write::<WorldCommands>().expect("the recorded edits").record(edit);
}

/// One tick of the app, which makes the edits of the requests and applies them; an edit the rules refused is the error.
pub fn tick_and_check_accepted(runner: &mut Runner) -> Result<(), String> {
	runner.tick();
	let refused = runner.resources.write::<RefusedEdits>().expect("the refused edits").take();
	match refused.first() {
		Some(edit) => Err(format!("{edit:?}")),
		None => Ok(()),
	}
}

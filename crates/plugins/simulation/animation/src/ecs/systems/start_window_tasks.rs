//! Animation stage: a window the player was told to open or shut starts its state (spec world-interaction WI12, WI16).

use pz_actors::{LocalPlayer, WindowTask};
use pz_entities::Query;

use crate::ecs::components::animation_variables::AnimationVariables;
use crate::ecs::components::reported_events::ReportedEvents;
use crate::logic::window_states::begin;

type StartParts<'a> =
	(&'a mut WindowTask, &'a mut AnimationVariables, &'a mut ReportedEvents, &'a LocalPlayer);

/// For each task not started: the state's flag goes on, its outcome is empty and the event that leaves `idle` for the state is reported. It runs
/// before the machine, which enters the state in this update when the group allows it from the state the player is in (`run_window_states` drops
/// the task when it does not).
pub fn start_window_tasks(mut players: Query<StartParts<'_>>) {
	for (task, variables, events, _) in players.iter() {
		if task.started {
			continue;
		}
		events.report(begin(task.kind, variables));
		task.started = true;
	}
}

//! Animation stage: a window the player was told to climb through starts its state (spec player-traversal TV10 to TV12).

use pz_actors::LocalPlayer;
use pz_actors::WindowClimb;
use pz_actors::placement::Position;
use pz_entities::Query;
use pz_player::logic::window_slide::begin_climb;
use pz_player::{Locomotion, VaultTravel};

use crate::ecs::components::animation_variables::AnimationVariables;
use crate::ecs::components::reported_events::ReportedEvents;
use crate::logic::traversal::variables::{CLIMB_WINDOW_OUTCOME, SUCCESS};
use crate::logic::window_states::CLIMB_WINDOW_EVENT;

type StartParts<'a> = (
	&'a mut WindowClimb,
	&'a mut AnimationVariables,
	&'a mut ReportedEvents,
	&'a mut Locomotion,
	&'a Position,
	&'a LocalPlayer,
);

/// For each climb not started: the outcome is `success`, the event that leaves the gait's state for the climb is reported, and the character moves by the
/// climb from the next update on, toward the side of the window it is not on. It runs before the machine, which enters the state in this update when the
/// group allows it from the state the player is in (`run_window_climbs` drops the climb when it does not).
// pzr:dev D1170 a climb through a window always has the outcome success: the far square's counter, missing floor and sheet rope (obstacle, fall, rope) and the interruptions by zombies and drink are not built
pub fn start_window_climbs(mut players: Query<StartParts<'_>>) {
	for (climb, variables, events, locomotion, position, _) in players.iter() {
		if climb.started {
			continue;
		}
		let [column, row, _] = climb.square;
		let (side, slide) = begin_climb(column, row, climb.north, (position.x, position.y));
		variables.set_text(CLIMB_WINDOW_OUTCOME, SUCCESS);
		events.report(CLIMB_WINDOW_EVENT);
		locomotion.vault = Some(VaultTravel::through_window(side, slide));
		climb.started = true;
	}
}

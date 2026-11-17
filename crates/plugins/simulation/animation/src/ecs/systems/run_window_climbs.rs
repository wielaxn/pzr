//! Animation stage: a window climb runs with its state (spec player-traversal TV10, TV11).

use pz_actors::LocalPlayer;
use pz_actors::WindowClimb;
use pz_entities::hecs::Entity;
use pz_entities::{Commands, Query};
use pz_player::Locomotion;

use crate::ecs::components::action_machine::ActionMachine;
use crate::ecs::components::animation_variables::AnimationVariables;
use crate::logic::traversal::state_effects::is_window;
use crate::logic::traversal::variables::CLIMB_WINDOW_STARTED;

type RunParts<'a> = (
	Entity,
	&'a WindowClimb,
	&'a ActionMachine,
	&'a AnimationVariables,
	&'a mut Locomotion,
	&'a LocalPlayer,
);

/// A started climb whose state is not the machine's is over (or never began): the move by the climb stops and the climb is taken away.
/// In the state, the character crosses the window's edge once the start clip has ended (TV11: the clip's end sets `ClimbWindowStarted`).
pub fn run_window_climbs(
	mut commands: Commands,
	mut players: Query<RunParts<'_>>,
) {
	for (player, climb, machine, variables, locomotion, _) in players.iter() {
		if !climb.started {
			continue;
		}
		if !is_window(&machine.0.current) {
			locomotion.vault = None;
			commands.remove_one::<WindowClimb>(player);
			continue;
		}
		if let Some(slide) = locomotion.vault.as_mut().and_then(|vault| vault.window.as_mut()) {
			slide.crossing = variables.flag(CLIMB_WINDOW_STARTED);
		}
	}
}

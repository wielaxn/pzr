//! Which gait the player moves in: walk, run or sprint (spec player-locomotion PL-G1 to PL-G4). The keys that switch a gait on are
//! [`crate::types::toggle_state::ToggleState`] (PL-I4).

pub use crate::types::gait_toggles::GaitToggles;
pub use crate::types::toggle_state::ToggleState;

/// How a moving player moves. Sneaking is a separate flag: it changes the clip, not the gait.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Gait {
	Walk,
	Run,
	Sprint,
}

/// PL-G2: at this endurance moodle level or above the run key is ignored and the walk clip plays.
const RUN_REFUSED_FROM_ENDURANCE_LEVEL: u8 = 3;
/// PL-G3: at this endurance moodle level or above the sprint key plays the run.
const SPRINT_REFUSED_FROM_ENDURANCE_LEVEL: u8 = 2;
/// PL-G4: a sprinter whose shown `WalkSpeed` (see [`shown_walk_speed`]) is below this is put back to a run.
const SPRINT_MINIMUM_WALK_VARIABLE: f32 = 0.4;
/// PL-G4: a sprinter whose signed walk injury variable is above this is put back to a run. The sign is kept on purpose, as in the
/// original: a wound that makes the variable negative does not stop a sprint (quirk Q-loco-1).
const SPRINT_MAXIMUM_WALK_INJURY: f32 = 0.5;

/// What the gait decision reads of the player.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GaitInputs {
	/// A move direction is present.
	pub moving: bool,
	/// The player moved in the update before (it did not stand).
	pub moved_last_update: bool,
	/// The run key is down (or run is forced).
	pub run_wanted: bool,
	/// The sprint key is down (or sprint is forced).
	pub sprint_wanted: bool,
	pub endurance_level: u8,
	/// Either hand holds an item that forbids sprinting (the umbrellas: `EquippedNoSprint`).
	pub hand_item_forbids_sprint: bool,
	/// The player's square holds a tree or hedge, or a collapsed fence.
	pub on_trees_or_collapsed_fence: bool,
	/// The `WalkSpeed` the player shows ([`shown_walk_speed`]).
	pub walk_variable: f32,
	pub walk_injury: f32,
}

/// The gait chosen, and the trip a forced stop of a sprint causes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GaitChoice {
	/// `None` when the player stands.
	pub gait: Option<Gait>,
	/// The sprint was put back to a run, and the sprint toggle is switched off with it.
	pub sprint_forced_off: bool,
	/// A sprint into trees or a collapsed fence: the player falls (the bumped fall with obstacle type tree).
	pub trips: bool,
}

impl GaitChoice {
	fn standing() -> GaitChoice {
		GaitChoice {
			gait: None,
			sprint_forced_off: false,
			trips: false,
		}
	}

	fn moving_in(gait: Gait) -> GaitChoice {
		GaitChoice {
			gait: Some(gait),
			sprint_forced_off: false,
			trips: false,
		}
	}
}

/// PL-G3: whether the sprint key is obeyed.
fn may_sprint(inputs: &GaitInputs) -> bool {
	inputs.sprint_wanted
		&& inputs.endurance_level < SPRINT_REFUSED_FROM_ENDURANCE_LEVEL
		&& !inputs.hand_item_forbids_sprint
}

/// PL-G4a: the `WalkSpeed` the player shows, which the sprint test reads: the run variable while it runs or sprints, the walk variable otherwise.
pub fn shown_walk_speed(
	last_gait: Option<Gait>,
	walk_variable: f32,
	run_variable: f32,
) -> f32 {
	if matches!(last_gait, Some(Gait::Run | Gait::Sprint)) {
		run_variable
	} else {
		walk_variable
	}
}

/// PL-G4: whether a sprint is put back to a run, and if so whether the player trips.
fn sprint_stopped(inputs: &GaitInputs) -> bool {
	inputs.on_trees_or_collapsed_fence
		|| inputs.walk_variable < SPRINT_MINIMUM_WALK_VARIABLE
		|| inputs.walk_injury > SPRINT_MAXIMUM_WALK_INJURY
}

/// PL-G1 to PL-G4, LM1: the gait of this update. A sprint key whose conditions fail runs, and a run needs the endurance to allow it. A
/// player that stood in the update before runs for its first update of a sprint and sprints from the second: of 372 starts from standing
/// with the sprint key down in the stock's captures (87 runs), 370 had the run flag and the run's body step in the first moving update (the
/// other two were real-key-event runs that walked first) and none sprinted at once.
pub fn choose_gait(inputs: &GaitInputs) -> GaitChoice {
	if !inputs.moving {
		return GaitChoice::standing();
	}
	if may_sprint(inputs) {
		if sprint_stopped(inputs) {
			return GaitChoice {
				gait: Some(Gait::Run),
				sprint_forced_off: true,
				trips: inputs.on_trees_or_collapsed_fence,
			};
		}
		return GaitChoice::moving_in(if inputs.moved_last_update {
			Gait::Sprint
		} else {
			Gait::Run
		});
	}
	let runs = (inputs.run_wanted || inputs.sprint_wanted)
		&& inputs.endurance_level < RUN_REFUSED_FROM_ENDURANCE_LEVEL;
	GaitChoice::moving_in(if runs {
		Gait::Run
	} else {
		Gait::Walk
	})
}

/// PL-A1: the gait of an aiming player. The run and sprint keys are forced off for the speed decision, so a player that aims and has a move
/// direction walks (it strafes at the aim speed, client-rates G5); without one it stands.
pub fn choose_aiming_gait(moving: bool) -> GaitChoice {
	if moving {
		GaitChoice::moving_in(Gait::Walk)
	} else {
		GaitChoice::standing()
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn healthy() -> GaitInputs {
		GaitInputs {
			moving: true,
			moved_last_update: true,
			run_wanted: false,
			sprint_wanted: false,
			endurance_level: 0,
			hand_item_forbids_sprint: false,
			on_trees_or_collapsed_fence: false,
			walk_variable: 0.8,
			walk_injury: 0.0,
		}
	}

	fn gait_of(inputs: GaitInputs) -> Option<Gait> {
		choose_gait(&inputs).gait
	}

	#[test]
	fn a_player_with_no_direction_stands() {
		let inputs = GaitInputs {
			moving: false,
			sprint_wanted: true,
			..healthy()
		};
		assert_eq!(gait_of(inputs), None);
	}

	#[test]
	fn the_keys_choose_walk_run_or_sprint() {
		assert_eq!(gait_of(healthy()), Some(Gait::Walk));
		let run = GaitInputs {
			run_wanted: true,
			..healthy()
		};
		assert_eq!(gait_of(run), Some(Gait::Run));
		let sprint = GaitInputs {
			sprint_wanted: true,
			..healthy()
		};
		assert_eq!(gait_of(sprint), Some(Gait::Sprint));
	}

	/// Client-rates G9: at endurance level 2 the sprint key plays the run, at level 3 the run and sprint keys play the walk.
	#[test]
	fn tiredness_refuses_the_sprint_at_level_two_and_the_run_at_level_three() {
		let at_level = |endurance_level, run_wanted, sprint_wanted| {
			gait_of(GaitInputs {
				endurance_level,
				run_wanted,
				sprint_wanted,
				..healthy()
			})
		};
		assert_eq!(at_level(1, false, true), Some(Gait::Sprint));
		assert_eq!(at_level(2, false, true), Some(Gait::Run));
		assert_eq!(at_level(2, true, false), Some(Gait::Run));
		assert_eq!(at_level(3, true, false), Some(Gait::Walk));
		assert_eq!(at_level(3, false, true), Some(Gait::Walk));
		assert_eq!(at_level(4, true, true), Some(Gait::Walk));
	}

	#[test]
	fn an_umbrella_in_a_hand_refuses_the_sprint() {
		let inputs = GaitInputs {
			sprint_wanted: true,
			hand_item_forbids_sprint: true,
			..healthy()
		};
		assert_eq!(gait_of(inputs), Some(Gait::Run));
	}

	/// LM1: the first moving update of a sprint from standing is a run; the sprint is on from the second.
	#[test]
	fn a_sprint_from_standing_runs_for_one_update() {
		let from_standing = GaitInputs {
			sprint_wanted: true,
			moved_last_update: false,
			..healthy()
		};
		assert_eq!(gait_of(from_standing), Some(Gait::Run));
		assert!(!choose_gait(&from_standing).sprint_forced_off);
		assert_eq!(
			gait_of(GaitInputs {
				moved_last_update: true,
				..from_standing
			}),
			Some(Gait::Sprint)
		);
	}

	/// PL-G4a: at heavy-load level 2 (walk variable 0.50, run variable 0.35) a runner shows 0.35, so the stock never sprints there.
	#[test]
	fn the_sprint_test_reads_the_run_variable_while_the_player_runs() {
		assert_eq!(shown_walk_speed(Some(Gait::Run), 0.5, 0.35), 0.35);
		assert_eq!(shown_walk_speed(Some(Gait::Sprint), 0.5, 0.35), 0.35);
		assert_eq!(shown_walk_speed(Some(Gait::Walk), 0.5, 0.35), 0.5);
		assert_eq!(shown_walk_speed(None, 0.5, 0.35), 0.5);
		let sprinting = GaitInputs {
			sprint_wanted: true,
			moved_last_update: true,
			walk_variable: shown_walk_speed(Some(Gait::Run), 0.5, 0.35),
			..healthy()
		};
		assert_eq!(gait_of(sprinting), Some(Gait::Run));
		assert!(choose_gait(&sprinting).sprint_forced_off);
	}

	/// PL-G4: trees and collapsed fences, a walk variable under 0.4 and a signed injury over 0.5 put a sprint back to a run.
	#[test]
	fn a_sprint_is_put_back_to_a_run_by_trees_a_slow_walk_or_a_hurt_leg() {
		let sprinting = GaitInputs {
			sprint_wanted: true,
			..healthy()
		};
		let slow = GaitInputs {
			walk_variable: 0.39,
			..sprinting
		};
		assert_eq!(choose_gait(&slow).gait, Some(Gait::Run));
		assert!(choose_gait(&slow).sprint_forced_off && !choose_gait(&slow).trips);
		let hurt = GaitInputs {
			walk_injury: 0.51,
			..sprinting
		};
		assert_eq!(gait_of(hurt), Some(Gait::Run));
		let trees = GaitInputs {
			on_trees_or_collapsed_fence: true,
			..sprinting
		};
		assert_eq!(gait_of(trees), Some(Gait::Run));
		assert!(choose_gait(&trees).trips, "a sprint into trees trips");
	}

	/// Q-loco-1: the injury is signed, so a wound that makes the variable negative does not stop a sprint.
	#[test]
	fn a_negative_walk_injury_does_not_stop_a_sprint() {
		let inputs = GaitInputs {
			sprint_wanted: true,
			walk_injury: -1.5,
			..healthy()
		};
		assert_eq!(gait_of(inputs), Some(Gait::Sprint));
	}

	/// PL-A1: whatever the run and sprint keys say, an aiming player walks.
	#[test]
	fn an_aiming_player_walks_or_stands() {
		assert_eq!(choose_aiming_gait(true).gait, Some(Gait::Walk));
		assert_eq!(choose_aiming_gait(false).gait, None);
		assert!(!choose_aiming_gait(true).sprint_forced_off && !choose_aiming_gait(true).trips);
	}
}

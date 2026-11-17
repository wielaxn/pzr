//! Movement stage: walk, run or sprint from the keys and the player's state (PL-G1 to PL-G4, PL-I4).

use pz_actors::LocalPlayer;
use pz_actors::logic::moodles::{MoodleType, Moodles};
use pz_entities::hecs::Entity;
use pz_entities::{In, Out, Query, Res};
use pz_options::ControlOptions;

use crate::ecs::components::{AdjustedVariables, GroundUnderfoot, Locomotion};
use crate::ecs::handoffs::{Aims, Gaits, MoveIntents};
use crate::logic::gait::{GaitInputs, choose_aiming_gait, choose_gait, shown_walk_speed};
use crate::types::{GaitToggles, HeldKeys, KeyFlow};

type GaitParts<'a> = (
	Entity,
	&'a mut Locomotion,
	&'a Moodles,
	&'a AdjustedVariables,
	&'a GroundUnderfoot,
	&'a LocalPlayer,
);

pub fn player_gait(
	options: Res<ControlOptions>,
	intents: In<MoveIntents>,
	aims: In<Aims>,
	mut gaits: Out<Gaits>,
	mut players: Query<GaitParts<'_>>,
) {
	let toggles = GaitToggles::from_options(&options);
	for (entity, locomotion, moodles, variables, ground, _) in players.iter() {
		// TV4: a vault does not read the keys: the gait, and with it the variables of the animation, stay as they were until the state is
		// left (measured: a vault that the keys were released in kept `isMoving` and `isRunning` to its last update). Other states that
		// ignore movement are not measured.
		let Some((_, intent)) = intents.0.iter().find(|(asked, _)| *asked == entity) else {
			continue;
		};
		let moving = intent.direction.is_some();
		locomotion.held = HeldKeys {
			moving,
			hurrying: intent.run_down || locomotion.toggles.force_run,
		};
		// TV28c: a knocked-down, getting-up or lying character does not read the keys either: its gait variables stay as they were when the state began
		if locomotion.vault.is_some() || locomotion.lying_down {
			continue;
		}
		let (run_wanted, sprint_wanted) = locomotion.toggles.update_with_presses(
			toggles,
			moving,
			KeyFlow {
				down: intent.run_down,
				presses: intent.run_presses,
			},
			KeyFlow {
				down: intent.sprint_down,
				presses: intent.sprint_presses,
			},
		);
		// PL-A1: while aiming the run and sprint keys are off for the speed decision
		let choice = if aims.of(entity).is_some() {
			choose_aiming_gait(moving)
		} else {
			choose_gait(&GaitInputs {
				moving,
				moved_last_update: locomotion.gait.is_some(),
				run_wanted,
				sprint_wanted,
				endurance_level: moodles.level(MoodleType::Endurance),
				hand_item_forbids_sprint: locomotion.hand_item_forbids_sprint,
				on_trees_or_collapsed_fence: ground.0.tree_size.is_some_and(|size| size > 2),
				walk_variable: shown_walk_speed(locomotion.gait, variables.0.walk, variables.0.run),
				walk_injury: variables.0.walk_injury,
			})
		};
		if choice.sprint_forced_off {
			locomotion.toggles.switch_sprint_off();
		}
		locomotion.gait = choice.gait;
		gaits.0.push((entity, choice));
	}
}

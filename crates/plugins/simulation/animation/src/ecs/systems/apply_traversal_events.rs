//! Animation stage: the node events that act on the player's movement and collision (player-traversal TV40).

use pz_actors::logic::perks::Perk;
use pz_actors::{LocalPlayer, Skills};
use pz_core::WorldRng;
use pz_entities::{In, Query, Res, ResMut, Time};
use pz_player::{
	HandDropCause, HandRequest, HandRequests, Locomotion, Separation, knee_routine_drops_hands,
};
use pz_stages::{SimStage, WorldSeedNumber};

use crate::ecs::components::animation_variables::AnimationVariables;
use crate::ecs::handoffs::FiredEvents;
use crate::logic::traversal::variables::{
	BUMP_DONE, CLIMB_FENCE_OUTCOME, FALL_ON_FRONT, turn_on,
};
use crate::types::VariableValue;

/// The vault clip says whether the character is collidable again (at its half), with `true` or `false` as the parameter.
const SET_COLLIDABLE: &str = "SetCollidable";

/// The stumble of a sprint lands on the knees at a tenth of its clip (TV6): the sprint is switched off.
const VAULT_SPRINT_FALL_LANDED: &str = "VaultSprintFallLanded";

/// The knee routine of a stumble: the character is on its knees (player-traversal TF5).
const FALLEN_ON_KNEES: &str = "FallenOnKnees";

/// The vault clip starts (TV40): when its outcome is the stumble the character will lie on its front, and the get-up that follows is the scramble.
const VAULT_OVER_STARTED: &str = "VaultOverStarted";
const STUMBLE_OUTCOME: &str = "fall";

type EventParts<'a> = (
	&'a mut Locomotion,
	&'a mut Separation,
	&'a mut AnimationVariables,
	Option<&'a Skills>,
	&'a LocalPlayer,
);

/// `SetCollidable` makes the player solid to the others or not; `VaultSprintFallLanded` puts the sprint toggle off; `VaultOverStarted` of a stumble sets the flags of the fall. The other node events
/// of the traversal (`FallenOnKnees`, `EventClimbLadderStop`) are announced and reported to the machine by `fire_node_events`; the knee
/// routine's dropped items (weapon-equip WE16) are asked of the host here, and the rest of it (hat, dirt, scratches: player-traversal TF5) belongs to
/// the body plugin. `VaultSprintFallLanded` and the knee routine's drop ask the host to drop the items of both hands (specified, not measured).
pub fn apply_traversal_events(
	time: Res<Time>,
	seed: Res<WorldSeedNumber>,
	fired: In<FiredEvents>,
	mut hand_requests: ResMut<HandRequests>,
	mut players: Query<EventParts<'_>>,
) {
	for event in &fired.0 {
		let mut view = players.view();
		let Some((locomotion, separation, variables, skills, _)) = view.get_mut(event.actor)
		else {
			continue;
		};
		match event.name.as_str() {
			SET_COLLIDABLE => {
				separation.solid = VariableValue::Text(event.parameter.clone()).as_flag();
			}
			VAULT_SPRINT_FALL_LANDED => {
				locomotion.toggles.switch_sprint_off();
				ask_to_drop_hands(&mut hand_requests, event.actor, HandDropCause::SprintVaultLanding);
			}
			FALLEN_ON_KNEES => {
				let mut rng = WorldRng::for_stream(
					seed.phase_seed(time.ticks(), SimStage::Animation),
					event.actor.to_bits().get(),
				);
				let nimble = skills.map_or(0, |skills| skills.level(Perk::Nimble));
				if knee_routine_drops_hands(nimble, &mut rng) {
					ask_to_drop_hands(&mut hand_requests, event.actor, HandDropCause::Stumble);
				}
			}
			VAULT_OVER_STARTED if variables.text(CLIMB_FENCE_OUTCOME) == STUMBLE_OUTCOME => {
				turn_on(&[FALL_ON_FRONT, BUMP_DONE], variables);
			}
			_ => {}
		}
	}
}

fn ask_to_drop_hands(
	requests: &mut HandRequests,
	player: pz_entities::hecs::Entity,
	cause: HandDropCause,
) {
	requests.0.push(HandRequest::DropHands {
		player,
		cause,
	});
}

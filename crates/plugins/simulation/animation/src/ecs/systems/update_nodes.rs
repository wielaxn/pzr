//! Animation stage: nodes start, give way and fade as the choice changes (animation-state AS13, AS14, AS16).

use pz_core::WorldRng;
use pz_entities::{In, Query, Res, Time};
use pz_stages::{SimStage, WorldSeedNumber};

use crate::ecs::components::animation_kind::AnimationKind;
use crate::ecs::components::animation_variables::AnimationVariables;
use crate::ecs::components::animator::Animator;
use crate::ecs::components::reported_events::ReportedEvents;
use crate::ecs::handoffs::NodeChoices;
use crate::ecs::resources::animation_library::AnimationLibrary;
use crate::ecs::resources::clip_store::ClipStore;
use crate::logic::layer_update::{
	advance_fades, apply_transitions, no_condition_signal_goes_out, reconcile_layer, update_shares,
};

/// A root layer node with more weight than this shows.
const ROOT_SHOWS_WEIGHT: f32 = 0.05;

/// The event the animator announces once when no node of a layer's state passes (animation-state AS11).
const NO_CONDITION_EVENT: &str = "NoAnimConditionsPass";

type AnimatorParts<'a> =
	(&'a AnimationKind, &'a mut Animator, &'a AnimationVariables, &'a mut ReportedEvents);

pub fn update_nodes(
	choices: In<NodeChoices>,
	library: Res<AnimationLibrary>,
	clips: Res<ClipStore>,
	time: Res<Time>,
	seed: Res<WorldSeedNumber>,
	mut actors: Query<AnimatorParts<'_>>,
) {
	let seconds = time.delta() as f32;
	let duration_of = |clip: &str| clips.duration(clip);
	for choice in &choices.0 {
		let mut view = actors.view();
		let Some((kind, animator, variables, events)) = view.get_mut(choice.actor) else {
			continue;
		};
		let Some(kind) = library.kind(&kind.0) else {
			continue;
		};
		let mut rng = WorldRng::for_stream(
			seed.phase_seed(time.ticks(), SimStage::Animation),
			choice.actor.to_bits().get(),
		);
		let mut draw = || rng.unit_f64() as f32;
		let mut changes = Vec::new();
		// The actor always plays something: the sub-layer's late start waits for a root layer that still shows (above this weight).
		let root_shows = animator.layers.first().is_some_and(|root| {
			root.nodes.iter().any(|live| !live.held && live.weight() > ROOT_SHOWS_WEIGHT)
		});
		let child_running = animator.layers.iter().skip(1).any(|layer| layer.state.is_some());
		for (index, (layer, chosen)) in animator.layers.iter_mut().zip(&choice.layers).enumerate() {
			// A sub-layer that takes another state over playing nodes starts that state's nodes one update later, as the stock's does.
			let deferred = index > 0 && root_shows && layer.changes_state_over_playing_nodes();
			let chosen: &[usize] = if deferred {
				&[]
			} else {
				chosen
			};
			let (report, layer_changes) =
				reconcile_layer(layer, kind, variables, chosen, index > 0, &mut draw, &duration_of);
			if deferred {
				layer.signalled_no_node = false;
			}
			layer.last_state.clone_from(&layer.state);
			if no_condition_signal_goes_out(report, deferred, index == 0, child_running) {
				events.report(NO_CONDITION_EVENT);
			}
			changes.push(layer_changes);
		}
		apply_transitions(&mut animator.layers, kind, variables, &changes);
		for layer in &mut animator.layers {
			update_shares(layer, kind, variables);
			advance_fades(layer, seconds, &duration_of);
		}
	}
}

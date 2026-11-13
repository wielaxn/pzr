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
use crate::ecs::resources::idle_blend_variant::IdleBlendVariant;
use crate::logic::layer_update::{
	advance_fades, apply_transitions, reconcile_layer, update_shares,
};
use crate::logic::outline_ties::NodeTies;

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
	variant: Res<IdleBlendVariant>,
	mut actors: Query<AnimatorParts<'_>>,
) {
	let seconds = time.delta() as f32;
	let duration_of = |clip: &str| clips.duration(clip);
	let ties = NodeTies {
		variant: *variant,
		world_seed: seed.0,
	};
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
		for (index, (layer, chosen)) in animator.layers.iter_mut().zip(&choice.layers).enumerate() {
			let (report, layer_changes) =
				reconcile_layer(layer, kind, variables, chosen, index > 0, &mut draw, &duration_of);
			if report.no_node_passes {
				events.report_in_layer(index, NO_CONDITION_EVENT);
			}
			changes.push(layer_changes);
		}
		apply_transitions(&mut animator.layers, kind, variables, &changes);
		for layer in &mut animator.layers {
			update_shares(layer, kind, variables, &ties);
			advance_fades(layer, kind, variables, seconds, &duration_of);
		}
	}
}

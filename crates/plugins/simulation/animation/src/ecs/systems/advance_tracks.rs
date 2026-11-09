//! Animation stage: every playing track moves in time (animation-clips AC7, animation-state AS17).

use pz_entities::hecs::Entity;
use pz_entities::{Out, Query, Res, Time};

use crate::ecs::components::animation_kind::AnimationKind;
use crate::ecs::components::animator::Animator;
use crate::ecs::handoffs::{ActorTrackSteps, TrackSteps};
use crate::ecs::resources::animation_library::AnimationLibrary;
use crate::ecs::resources::clip_store::ClipStore;
use crate::logic::root_bone_weight::set_root_bone_weights;
use crate::logic::track_clock::advance_layer_tracks;

pub fn advance_tracks(
	library: Res<AnimationLibrary>,
	clips: Res<ClipStore>,
	time: Res<Time>,
	mut steps: Out<TrackSteps>,
	mut actors: Query<(Entity, &AnimationKind, &mut Animator)>,
) {
	let seconds = time.delta() as f32;
	let duration_of = |clip: &str| clips.duration(clip);
	for (actor, kind, animator) in actors.iter() {
		let Some(kind) = library.kind(&kind.0) else {
			continue;
		};
		let mut all = Vec::new();
		for (index, layer) in animator.layers.iter_mut().enumerate() {
			all.extend(advance_layer_tracks(layer, index, kind, seconds, &duration_of));
		}
		if let Some(skeleton) = clips.skeleton() {
			set_root_bone_weights(&mut all, kind, skeleton);
		}
		steps.0.push(ActorTrackSteps {
			actor,
			steps: all,
		});
	}
}

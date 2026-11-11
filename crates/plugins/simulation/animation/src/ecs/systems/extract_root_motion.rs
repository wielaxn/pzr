//! Animation stage: the movement the clips gave in this update (animation-clips AC15, AC16).

use pz_entities::{In, Query, Res, Time};

use crate::ecs::components::root_motion::RootMotion;
use crate::ecs::handoffs::TrackSteps;
use crate::ecs::resources::clip_store::ClipStore;
use crate::logic::root_motion::{update_movement, update_rotation, update_turn_lean};

pub fn extract_root_motion(
	steps: In<TrackSteps>,
	clips: Res<ClipStore>,
	time: Res<Time>,
	mut actors: Query<&mut RootMotion>,
) {
	for actor_steps in &steps.0 {
		let mut view = actors.view();
		let Some(motion) = view.get_mut(actor_steps.actor) else {
			continue;
		};
		let (rotation, rotation_weight) = update_rotation(&actor_steps.steps, &clips);
		let (local, turning) = update_movement(&actor_steps.steps, &clips);
		*motion = RootMotion {
			local,
			turning,
			turn_lean: update_turn_lean(&actor_steps.steps),
			seconds: time.delta() as f32,
			rotation,
			rotation_weight,
		};
	}
}

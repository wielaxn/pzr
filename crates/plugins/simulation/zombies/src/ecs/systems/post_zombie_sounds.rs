//! Zombies stage: the sounds the zombies made are heard by the next Zombies stage (noise-hearing N9).

use pz_entities::{In, ResMut};

use crate::ecs::handoffs::FollowOutcome;
use crate::ecs::resources::noise_queue::NoiseQueue;

/// Posts the sounds the zombies made, in entity order.
pub fn post_zombie_sounds(
	outcome: In<FollowOutcome>,
	mut queue: ResMut<NoiseQueue>,
) {
	for sound in &outcome.sounds {
		queue.post(*sound);
	}
}

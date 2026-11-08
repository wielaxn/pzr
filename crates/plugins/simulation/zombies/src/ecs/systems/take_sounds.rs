//! Zombies stage: takes the sounds posted since the zombies last listened (noise-hearing N1).

use pz_entities::{Out, ResMut};

use crate::ecs::handoffs::Sounds;
use crate::ecs::resources::noise_queue::NoiseQueue;

/// Empties the noise queue into the tick's list of sounds, in the order posted.
pub fn take_sounds(
	mut queue: ResMut<NoiseQueue>,
	mut sounds: Out<Sounds>,
) {
	sounds.0.extend(queue.take_all());
}

//! Zombies stage: takes the sounds posted since the zombies last listened (noise-hearing N1).

use pz_actors::{NoiseMade, NoisesMade};
use pz_entities::{Out, ResMut};

use crate::ecs::handoffs::Sounds;
use crate::ecs::resources::noise_queue::NoiseQueue;
use crate::logic::sound::{Sound, SoundSource};

/// Empties the noise queue into the tick's list of sounds, in the order posted.
pub fn take_sounds(
	mut queue: ResMut<NoiseQueue>,
	mut swings: ResMut<NoisesMade>,
	mut sounds: Out<Sounds>,
) {
	sounds.0.extend(queue.take_all());
	sounds.0.extend(swings.0.drain(..).map(swing_sound));
}

/// A noise a melee swing made is a sound of the player.
fn swing_sound(noise: NoiseMade) -> Sound {
	Sound {
		x: noise.x,
		y: noise.y,
		level: noise.level,
		radius: noise.radius,
		volume: noise.volume,
		source: SoundSource::Player,
	}
}

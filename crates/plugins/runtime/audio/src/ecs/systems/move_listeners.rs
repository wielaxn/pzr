//! The listener of each local player, put where the player's character stands.

use pz_actors::placement::Position;
use pz_entities::{Query, ResMut};

use crate::ecs::components::local_listener::LocalListener;
use crate::ecs::resources::audio_device::AudioDevice;
use crate::logic::pose::Pose;

/// Moves every local player's listener to the position of the character it follows.
pub fn move_listeners(
	mut device: ResMut<AudioDevice>,
	mut listeners: Query<(&LocalListener, &Position)>,
) {
	for (listener, position) in listeners.iter() {
		let pose = Pose::at(position.x as f32, position.y as f32, position.level as f32);
		device.set_listener(listener.0, pose);
	}
}

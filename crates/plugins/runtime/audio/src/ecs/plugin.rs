//! The audio plugin: plays what the simulation asked for, moves the listeners and steps the backend, in the Audio stage.

use pz_entities::{Plugin, PluginCtx};
use pz_stages::{SimStage, insert_unless_present};

use crate::ecs::resources::audio_device::AudioDevice;
use crate::ecs::resources::sound_requests::{MixChanges, SoundRequests};
use crate::ecs::systems::change_mix::change_mix;
use crate::ecs::systems::move_listeners::move_listeners;
use crate::ecs::systems::play_sound_requests::play_sound_requests;
use crate::ecs::systems::step_backend::step_backend;

/// Gives an app the mailboxes sounds are posted to and, unless the host inserted a device, a silent one; in the Audio stage it
/// applies the posted mix changes and sound requests, moves the listeners, and steps the backend, in that order.
///
/// A host that wants another backend inserts its [`AudioDevice`] before adding the plugin. A character a local player hears from
/// carries a [`LocalListener`](crate::ecs::components::local_listener::LocalListener) beside its position.
pub struct AudioPlugin;

impl Plugin for AudioPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		insert_unless_present(ctx, AudioDevice::silent());
		insert_unless_present(ctx, SoundRequests::default());
		insert_unless_present(ctx, MixChanges::default());
		let stage = SimStage::Audio;
		ctx.add_system(stage, change_mix);
		ctx.add_system(stage, play_sound_requests).after(change_mix);
		ctx.add_system(stage, move_listeners).after(play_sound_requests);
		ctx.add_system(stage, step_backend).after(move_listeners);
	}
}

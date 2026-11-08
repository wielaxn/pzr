//! Sound requests posted by the simulation, played by the backend.

use std::borrow::Cow;

use pz_entities::ResMut;

use crate::ecs::resources::audio_device::AudioDevice;
use crate::ecs::resources::sound_requests::SoundRequests;
use crate::logic::sound_backend::{Placement, SoundBackend};
use crate::types::sound_request::SoundRequest;

/// Parameters up to this many are handed to the backend from the stack; more take a vector.
const INLINE_PARAMETERS: usize = 8;

/// Passes every posted request to the backend, oldest first.
pub fn play_sound_requests(
	mut requests: ResMut<SoundRequests>,
	mut device: ResMut<AudioDevice>,
) {
	let posted = requests.take();
	let Some(backend) = device.backend() else {
		return;
	};
	for request in posted {
		apply_request(backend, request);
	}
}

fn apply_request(
	backend: &mut dyn SoundBackend,
	request: SoundRequest,
) {
	match request {
		SoundRequest::Play {
			event,
			placement,
			parameters,
		} => play_with_parameters(backend, &event, placement, &parameters),
		SoundRequest::Stop {
			id,
			mode,
		} => backend.stop(id, mode),
		SoundRequest::Move {
			id,
			pose,
		} => backend.set_pose(id, pose),
		SoundRequest::SetParameter {
			id,
			name,
			value,
		} => backend.set_parameter(id, &name, value),
	}
}

/// Starts an event with its first parameter values, borrowing the names the request owns.
fn play_with_parameters(
	backend: &mut dyn SoundBackend,
	event: &str,
	placement: Placement,
	parameters: &[(Cow<'static, str>, f32)],
) {
	if parameters.len() > INLINE_PARAMETERS {
		let borrowed: Vec<(&str, f32)> =
			parameters.iter().map(|(name, value)| (name.as_ref(), *value)).collect();
		backend.play(event, placement, &borrowed);
		return;
	}
	let mut borrowed = [("", 0.0); INLINE_PARAMETERS];
	for (slot, (name, value)) in borrowed.iter_mut().zip(parameters) {
		*slot = (name.as_ref(), *value);
	}
	backend.play(event, placement, &borrowed[..parameters.len()]);
}

//! Mix changes posted by the game, applied to the backend.

use pz_entities::ResMut;

use crate::ecs::resources::audio_device::AudioDevice;
use crate::ecs::resources::sound_requests::MixChanges;
use crate::types::mix_change::MixChange;

/// Applies every posted change to the mix, oldest first.
pub fn change_mix(
	mut changes: ResMut<MixChanges>,
	mut device: ResMut<AudioDevice>,
) {
	for change in changes.take() {
		apply_change(&mut device, change);
	}
}

fn apply_change(
	device: &mut AudioDevice,
	change: MixChange,
) {
	if let MixChange::PauseForFocus(paused) = change {
		device.pause_for_focus(paused);
		return;
	}
	let Some(backend) = device.backend() else {
		return;
	};
	match change {
		MixChange::SetGlobal {
			name,
			value,
		} => backend.set_global(&name, value),
		MixChange::SetVca {
			path,
			volume,
		} => backend.set_vca(&path, volume),
		MixChange::SetBusVolume {
			path,
			volume,
		} => backend.set_bus_volume(&path, volume),
		MixChange::SetMasterVolume(volume) => backend.set_master_volume(volume),
		MixChange::PauseForFocus(_) => {}
	}
}

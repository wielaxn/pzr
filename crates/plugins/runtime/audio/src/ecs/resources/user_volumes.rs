//! The player's sound volumes, from the stock's client options, as the mix's user-volume handles.

use std::borrow::Cow;

use pz_options::SoundOptions;

use crate::ecs::resources::audio_device::AudioDevice;
use crate::logic::sound_backend::SoundBackend;
use crate::types::mix_change::MixChange;

/// The option scale is whole numbers 0 (silent) to 10 (full); the mix takes 0 to 1 (`spec/ui/options.md` O7: `v / 10`).
pub const OPTION_VOLUME_STEPS: f32 = 10.0;

/// The handle of the sound effects volume. The links from the four options to these handles are belief from the names
/// (`spec/audio/banks-and-events.md`, "17 VCAs"); the oracle's call trace has not confirmed them yet.
pub const EFFECTS_VCA: &str = "vca:/Settings_Sfx";
/// The handle of the music volume.
pub const MUSIC_VCA: &str = "vca:/Settings_Music";
/// The handle of the ambience volume.
pub const AMBIENCE_VCA: &str = "vca:/Settings_Ambience";
/// The handle of the vehicle engines volume.
pub const VEHICLE_ENGINES_VCA: &str = "vca:/Settings_VehicleEngines";

/// What the volume options say the mix's handles are, 0 to 1 each.
///
/// The stock sets the effects, music and vehicle engine groups to the option divided by ten, at start-up and whenever the option screen
/// changes one. The ambience group is set to full whatever `ambientVolume` says (the option is stored and read back, but the sound
/// does not follow it), and `jumpScareVolume` and the voice volumes move no handle here (the first only stores; voice chat is not played).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UserVolumes {
	pub effects: f32,
	pub music: f32,
	pub ambience: f32,
	pub vehicle_engines: f32,
}

impl UserVolumes {
	/// The handles the options give.
	pub fn from_sound_options(options: &SoundOptions) -> UserVolumes {
		UserVolumes {
			effects: volume_of(options.sound_volume),
			music: volume_of(options.music_volume),
			ambience: 1.0,
			vehicle_engines: volume_of(options.vehicle_engine_volume),
		}
	}

	/// The mix changes that set the four handles, for a host that posts them to the [`MixChanges`](crate::MixChanges) mailbox.
	pub fn mix_changes(&self) -> Vec<MixChange> {
		self.handles()
			.into_iter()
			.map(|(path, volume)| MixChange::SetVca {
				path: Cow::Borrowed(path),
				volume,
			})
			.collect()
	}

	/// Sets the four handles on a backend. A silent backend only remembers them; a real device plays at those volumes.
	pub fn apply_to(
		&self,
		backend: &mut dyn SoundBackend,
	) {
		for (path, volume) in self.handles() {
			backend.set_vca(path, volume);
		}
	}

	/// Sets the four handles on the device's backend, when it has one.
	pub fn apply_to_device(
		&self,
		device: &mut AudioDevice,
	) {
		if let Some(backend) = device.backend() {
			self.apply_to(backend);
		}
	}

	fn handles(&self) -> [(&'static str, f32); 4] {
		[
			(EFFECTS_VCA, self.effects),
			(MUSIC_VCA, self.music),
			(AMBIENCE_VCA, self.ambience),
			(VEHICLE_ENGINES_VCA, self.vehicle_engines),
		]
	}
}

impl Default for UserVolumes {
	/// The stock's defaults: everything full (the ambient option's 5 does not move the ambience).
	fn default() -> UserVolumes {
		UserVolumes::from_sound_options(&SoundOptions::default())
	}
}

fn volume_of(option: u8) -> f32 {
	f32::from(option) / OPTION_VOLUME_STEPS
}

#[cfg(test)]
mod tests {
	use pz_options::ClientOptionsStore;

	use super::*;
	use crate::backend::silent::Silent;

	fn options_with(volumes: &[(&str, &str)]) -> SoundOptions {
		let mut store = ClientOptionsStore::defaults();
		for (name, text) in volumes {
			store.set(name, text).expect("a volume the stock accepts");
		}
		SoundOptions::from_options(store.options())
	}

	#[test]
	fn the_defaults_are_everything_full() {
		assert_eq!(
			UserVolumes::default(),
			UserVolumes {
				effects: 1.0,
				music: 1.0,
				ambience: 1.0,
				vehicle_engines: 1.0
			}
		);
	}

	#[test]
	fn effects_music_and_vehicle_engines_are_the_option_over_ten() {
		let options = options_with(&[
			("soundVolume", "3"),
			("musicVolume", "0"),
			("vehicleEngineVolume", "7"),
		]);
		let volumes = UserVolumes::from_sound_options(&options);
		assert_eq!(volumes.effects, 0.3);
		assert_eq!(volumes.music, 0.0);
		assert_eq!(volumes.vehicle_engines, 0.7);
	}

	#[test]
	fn the_ambience_stays_full_whatever_the_option_says() {
		let options = options_with(&[("ambientVolume", "0"), ("jumpScareVolume", "0")]);
		assert_eq!(UserVolumes::from_sound_options(&options).ambience, 1.0);
	}

	#[test]
	fn a_silent_backend_holds_the_computed_volumes() {
		let options = options_with(&[("soundVolume", "4"), ("musicVolume", "10")]);
		let mut backend = Silent::default();
		UserVolumes::from_sound_options(&options).apply_to(&mut backend);
		assert_eq!(backend.vca_volume(EFFECTS_VCA), Some(0.4));
		assert_eq!(backend.vca_volume(MUSIC_VCA), Some(1.0));
		assert_eq!(backend.vca_volume(AMBIENCE_VCA), Some(1.0));
		assert_eq!(backend.vca_volume(VEHICLE_ENGINES_VCA), Some(1.0));
	}

	#[test]
	fn the_mix_changes_set_the_same_four_handles() {
		let changes = UserVolumes::default().mix_changes();
		assert_eq!(changes.len(), 4);
		assert!(changes.iter().all(|change| matches!(change, MixChange::SetVca { .. })));
	}
}

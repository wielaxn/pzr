//! The client options about sound.

use pz_data_options::ClientOptions;

use crate::logic::value_reader::{flag, whole};

/// The sound options of `options.ini`: volumes are whole numbers from 0 (silent) to 10 (full).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SoundOptions {
	/// `soundVolume`: sound effects.
	pub sound_volume: u8,
	/// `musicVolume`: the music.
	pub music_volume: u8,
	/// `ambientVolume`: the ambient sounds.
	pub ambient_volume: u8,
	/// `jumpScareVolume`: the stingers.
	pub jump_scare_volume: u8,
	/// `vehicleEngineVolume`: vehicle engines.
	pub vehicle_engine_volume: u8,
	/// `vehicleStreamerMode`: held as the stock names it; no engine rule reads it yet.
	pub vehicle_streamer_mode: bool,
}

impl SoundOptions {
	/// The group read from the current values of the client options.
	pub fn from_options(options: &ClientOptions) -> SoundOptions {
		let volume = |name: &str| u8::try_from(whole(options, name).clamp(0, 10)).unwrap_or(0);
		SoundOptions {
			sound_volume: volume("soundVolume"),
			music_volume: volume("musicVolume"),
			ambient_volume: volume("ambientVolume"),
			jump_scare_volume: volume("jumpScareVolume"),
			vehicle_engine_volume: volume("vehicleEngineVolume"),
			vehicle_streamer_mode: flag(options, "vehicleStreamerMode"),
		}
	}
}

impl Default for SoundOptions {
	/// The stock's defaults.
	fn default() -> SoundOptions {
		SoundOptions::from_options(&ClientOptions::new())
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_defaults_are_the_stock_tables() {
		let stock = SoundOptions::default();
		assert_eq!(
			(
				stock.sound_volume,
				stock.music_volume,
				stock.ambient_volume,
				stock.jump_scare_volume,
				stock.vehicle_engine_volume
			),
			(10, 10, 5, 10, 10)
		);
		assert!(!stock.vehicle_streamer_mode);
	}

	#[test]
	fn a_volume_follows_the_option() {
		let mut options = ClientOptions::new();
		options.set_text("musicVolume", "3");
		assert_eq!(SoundOptions::from_options(&options).music_volume, 3);
	}
}

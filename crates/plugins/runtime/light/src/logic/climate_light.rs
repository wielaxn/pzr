//! The climate numbers the sky light is made of, as the client holds them for the local player (`spec/render/lighting-sky.md`, "Inputs").

/// The climate's global light colour outdoors: red, green and blue and an alpha, each 0 to 1 (a value above 1 counts as 1, `lighting.md` Li11).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExteriorColour {
	pub red: f32,
	pub green: f32,
	pub blue: f32,
	/// How far the colour pulls white toward itself: 0 leaves the light white.
	pub alpha: f32,
}

impl ExteriorColour {
	/// A white colour that changes nothing.
	pub const WHITE: ExteriorColour = ExteriorColour {
		red: 1.0,
		green: 1.0,
		blue: 1.0,
		alpha: 0.0,
	};
}

/// The numbers the sky light reads. The cloud, fog, precipitation, wind and global light intensity are not among them: they do not move the
/// squares (LS10).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClimateLight {
	/// The climate's ambient value, 0 to 1.
	pub ambient: f32,
	/// 0 by day, 1 in the dark of night.
	pub night_strength: f32,
	/// The daylight strength; the desaturation of the colour is weighted by it.
	pub daylight_strength: f32,
	/// How far the colour is pulled toward grey, 0 to 1.
	pub desaturation: f32,
	/// The moon float of the date: 0, 0.25, 0.5, 0.75 or 1 over the eight phases.
	pub moon: f32,
	pub exterior: ExteriorColour,
}

/// The sandbox option "darkness during night" (`NightDarkness`, 1 to 4, default 3): how much light a moonless night keeps (LS1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NightDarkness {
	PitchBlack,
	Dark,
	#[default]
	Normal,
	Bright,
}

impl NightDarkness {
	/// The option's number, 1 to 4.
	pub fn from_option(value: u8) -> Option<NightDarkness> {
		match value {
			1 => Some(NightDarkness::PitchBlack),
			2 => Some(NightDarkness::Dark),
			3 => Some(NightDarkness::Normal),
			4 => Some(NightDarkness::Bright),
			_ => None,
		}
	}
}

/// What the player and the options add to the sky light.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SkySettings {
	pub night_darkness: NightDarkness,
	/// The local player has the Night Vision trait (LS1: the ambient is held up to 0.2).
	pub night_vision: bool,
	/// The sky light reaches the squares with its red and blue channels exchanged, as the stock's does (quirk Q290, LS6); off, red lights red.
	pub swaps_red_and_blue: bool,
}

impl Default for SkySettings {
	fn default() -> SkySettings {
		SkySettings {
			night_darkness: NightDarkness::default(),
			night_vision: false,
			swaps_red_and_blue: true,
		}
	}
}

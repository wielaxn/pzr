//! The options that change how the weather is drawn (spec weather-draw.md, "Inputs"): the client options `renderPrecipitation` and
//! `precipitationSpeedMultiplier`, the sandbox `MaxRainFxIntensity` and `MaxFogIntensity`, and `fogQuality`.

/// `renderPrecipitation`: whether precipitation is drawn and whether the player's building cuts it out (ledger `render.weather.options.001`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrecipitationDrawing {
	/// 1: drawn through the player's mask, so the player's building stays dry.
	Masked,
	/// 2: drawn over everything, without a mask.
	Unmasked,
	/// 3: not drawn.
	Off,
}

/// `fogQuality` (0 to 2, file only).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FogQuality {
	/// 0: the row fog with six octaves of noise and every row.
	High,
	/// 1: the row fog with three octaves of noise and every second row.
	Medium,
	/// 2: the older ellipse veil and the fog particle layer.
	Ellipse,
}

/// The drawing options of one client.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeatherOptions {
	pub precipitation: PrecipitationDrawing,
	/// `precipitationSpeedMultiplier`: multiplies the speed of streaks and flakes (0.01 up to 1 and more).
	pub precipitation_speed: f32,
	/// Sandbox `MaxRainFxIntensity`, 1 to 3: the drawn precipitation is times 1, 0.75 or 0.5.
	pub max_rain_fx: u8,
	/// Sandbox `MaxFogIntensity`, 1 to 4: the drawn fog is at most 1, 0.75, 0.5 or 0.
	pub max_fog: u8,
	pub fog_quality: FogQuality,
}

impl WeatherOptions {
	/// The stock's defaults.
	pub const DEFAULT: WeatherOptions = WeatherOptions {
		precipitation: PrecipitationDrawing::Masked,
		precipitation_speed: 1.0,
		max_rain_fx: 1,
		max_fog: 1,
		fog_quality: FogQuality::High,
	};

	/// The share of the climate's precipitation the sandbox lets the picture show.
	pub fn rain_cap(&self) -> f32 {
		match self.max_rain_fx {
			2 => 0.75,
			3 => 0.5,
			_ => 1.0,
		}
	}

	/// The most fog the sandbox lets the picture show.
	pub fn fog_cap(&self) -> f32 {
		match self.max_fog {
			2 => 0.75,
			3 => 0.5,
			4 => 0.0,
			_ => 1.0,
		}
	}
}

impl Default for WeatherOptions {
	fn default() -> WeatherOptions {
		WeatherOptions::DEFAULT
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_sandbox_caps_follow_the_ledger() {
		let capped = |max_rain_fx, max_fog| WeatherOptions {
			max_rain_fx,
			max_fog,
			..WeatherOptions::DEFAULT
		};
		assert_eq!([1, 2, 3].map(|n| capped(n, 1).rain_cap()), [1.0, 0.75, 0.5]);
		assert_eq!([1, 2, 3, 4].map(|n| capped(1, n).fog_cap()), [1.0, 0.75, 0.5, 0.0]);
	}
}

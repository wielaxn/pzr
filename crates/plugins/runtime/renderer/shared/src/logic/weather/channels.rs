//! What the picture reads of the climate (spec weather-draw.md, "Inputs"): the final values of the channels the weather layers follow.

/// The new fog colour of a clear day.
pub const CLEAR_FOG_COLOUR: [f32; 3] = [0.9, 0.9, 0.95];

/// The climate's final channel values as a client holds them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeatherChannels {
	/// The precipitation intensity, 0 to 1.
	pub precipitation: f32,
	/// Whether the precipitation is snow (the climate's snow flag).
	pub is_snow: bool,
	/// The cloud intensity, 0 to 1.
	pub cloud: f32,
	/// The fog intensity, 0 to 1.
	pub fog: f32,
	/// The wind intensity, 0 to 1.
	pub wind: f32,
	/// The wind angle intensity, -1 to 1: only its sign slants the streaks.
	pub wind_angle: f32,
	/// The gust the streaks follow (`windTickFinal`), 0 to 1.
	pub gust: f32,
	/// The colour of the climate's new fog channel (weather WP18): pale and a little blue on a clear day, tinted in storms.
	pub fog_colour: [f32; 3],
}

impl WeatherChannels {
	/// Clear weather.
	pub const CLEAR: WeatherChannels = WeatherChannels {
		precipitation: 0.0,
		is_snow: false,
		cloud: 0.0,
		fog: 0.0,
		wind: 0.0,
		wind_angle: 0.0,
		gust: 0.0,
		fog_colour: CLEAR_FOG_COLOUR,
	};

	/// Whether anything of the weather is drawn at all.
	pub fn is_clear(&self) -> bool {
		self.precipitation <= 0.0 && self.cloud <= 0.0 && self.fog <= 0.0
	}
}

/// The player and the camera, as the weather layers need them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeatherView {
	/// The world picture's size: the window times the zoom.
	pub picture: (u32, u32),
	pub zoom: f32,
	/// The camera's offset in picture pixels: the layers' tiles keep their place in the world picture as the camera moves.
	pub camera_offset: (f32, f32),
	/// The player is in a building or a vehicle.
	pub indoors: bool,
}

impl WeatherView {
	pub fn new(
		picture: (u32, u32),
		zoom: f32,
	) -> WeatherView {
		WeatherView {
			picture,
			zoom,
			camera_offset: (0.0, 0.0),
			indoors: false,
		}
	}
}

//! What the weather layers put on a picture: textured rectangles in the world picture's pixels, in drawing order, and the fog the rows draw.

/// The picture a rectangle is cut from: the one white pixel the streaks use, the snow flakes and the cloud sprites.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeatherSprite {
	White,
	/// `snow_1` to `snow_3`: 0 to 2.
	Snow(u8),
	/// `clouds_0` to `clouds_5`: 0 to 5.
	Cloud(u8),
}

/// One streak, flake or cloud sprite: a rectangle with its long side along `axis`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ParticleQuad {
	pub centre: [f32; 2],
	/// Half the length along the axis and half the width across it, in picture pixels.
	pub half: [f32; 2],
	/// The unit vector of the long side.
	pub axis: [f32; 2],
	pub sprite: WeatherSprite,
	/// Red, green, blue and alpha (straight alpha).
	pub colour: [f32; 4],
}

/// The particle layers of one picture, back to front: clouds, snow, rain.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WeatherDraw {
	pub quads: Vec<ParticleQuad>,
	/// The fog the row fog is drawn with (stepped toward the climate's) and how far its noise has drifted.
	pub fog_intensity: f32,
	pub fog_drift: (f32, f32),
}

impl WeatherDraw {
	pub fn is_empty(&self) -> bool {
		self.quads.is_empty()
	}
}

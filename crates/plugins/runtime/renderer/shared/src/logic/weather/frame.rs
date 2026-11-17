//! The weather a frame carries to the GPU view: the channel values, the options, the player and the camera, and how to run the layer.

use std::sync::Arc;

use super::channels::{WeatherChannels, WeatherView};
use super::live::LiveWeather;
use super::fog::FogRect;
use super::mask::WeatherMask;
use super::options::WeatherOptions;
use super::textures::WeatherTextures;

/// How the view runs the weather layer for this picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayerRun {
	/// A picture of a steady weather, made from a layer that has had the time to settle (the harness, a still).
	Steady {
		seed: u64,
	},
	/// The layer of the client: it keeps its particles from picture to picture and steps by the time since the last one.
	Live,
}

/// The weather of one frame.
#[derive(Clone)]
pub struct WeatherFrame {
	pub channels: WeatherChannels,
	pub options: WeatherOptions,
	pub view: WeatherView,
	pub run: LayerRun,
	pub textures: Arc<WeatherTextures>,
	/// What the world gives the picture's weather: the rectangles of the row fog and the player's building.
	pub world: WorldFacts,
}

/// What the weather reads of the world: where the fog rows are, whether the player is in a building and the mask of that building.
#[derive(Debug, Clone, Default)]
pub struct WorldFacts {
	pub fog_rects: Vec<FogRect>,
	pub mask: Option<Arc<WeatherMask>>,
	/// Where the picture's top-left pixel lies in the mask's pixels: (0, 0) when the mask was made for this picture, the part's origin when the
	/// mask was made for the canvas the picture is a part of.
	pub mask_origin: (u32, u32),
}

/// Where a part of a canvas lies, as a weather frame made for the canvas needs it to be laid over the part (a played game's window).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PartOfCanvas {
	/// Where the part starts in the canvas, in pixels.
	pub origin: (u32, u32),
	/// The size of the part: the world picture of the window.
	pub picture: (u32, u32),
	/// The world position of the part's top-left pixel, in picture pixels (the camera's offsets).
	pub camera_offset: (f32, f32),
	pub zoom: f32,
}

impl WeatherFrame {
	/// This frame, made for a canvas with the world's facts (the fog rows, the player's building), as it is laid over `part` of that canvas with the
	/// climate and options of the moment: the rectangles move by the part's origin, the layer keeps its own particles from picture to picture.
	pub fn over_part(
		&self,
		live: &LiveWeather,
		part: &PartOfCanvas,
	) -> WeatherFrame {
		let shift = (part.origin.0 as f32, part.origin.1 as f32);
		let fog_rects = self
			.world
			.fog_rects
			.iter()
			.map(|rect| FogRect {
				left: rect.left - shift.0,
				top: rect.top - shift.1,
				..*rect
			})
			.collect();
		WeatherFrame {
			channels: live.channels,
			options: live.options,
			view: WeatherView {
				picture: part.picture,
				zoom: part.zoom,
				camera_offset: part.camera_offset,
				indoors: self.view.indoors,
			},
			run: LayerRun::Live,
			textures: self.textures.clone(),
			world: WorldFacts {
				fog_rects,
				mask: self.world.mask.clone(),
				mask_origin: part.origin,
			},
		}
	}
}

impl std::fmt::Debug for WeatherFrame {
	fn fmt(
		&self,
		f: &mut std::fmt::Formatter<'_>,
	) -> std::fmt::Result {
		f.debug_struct("WeatherFrame")
			.field("channels", &self.channels)
			.field("view", &self.view)
			.field("run", &self.run)
			.finish_non_exhaustive()
	}
}

/// The multiplier of one update of a client frame that took `seconds`: the speed's factor 1, the frame-time factor (30 per second) and 0.8.
// pzr:dev D781 a client frame steps the weather layer by 0.8 x 30 x its seconds (the game speed's factor taken as 1); the stock's multiplier of the update is not measured
pub fn update_multiplier(seconds: f32) -> f32 {
	const FRAME_TIME_FACTOR_PER_SECOND: f32 = 30.0;
	const MULTIPLIER_SCALE: f32 = 0.8;
	const LONGEST_FRAME_SECONDS: f32 = 0.25;
	seconds.clamp(0.0, LONGEST_FRAME_SECONDS) * FRAME_TIME_FACTOR_PER_SECOND * MULTIPLIER_SCALE
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_frame_of_a_thirtieth_of_a_second_is_0_8_of_an_update() {
		assert!((update_multiplier(1.0 / 30.0) - 0.8).abs() < 1e-5);
	}
}

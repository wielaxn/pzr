//! The weather and day-length packet sent at world entry (spec packets-second-set W1).

use crate::error::Result;
use crate::fields::Flag;
use crate::reader::Reader;
use crate::writer::Writer;

/// The erosion clock inside the weather packet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ErosionClock {
	/// Epoch ticks.
	pub epoch_ticks: i32,
	/// Ticks.
	pub ticks: i32,
	/// Epoch.
	pub epoch: i32,
	/// Snow fraction.
	pub snow: u8,
	/// Snow fraction yesterday.
	pub snow_yesterday: u8,
	/// Time of day in hours.
	pub time_of_day: f32,
}

/// Weather state (id 188, server to client), spec W1.
#[derive(Debug, Clone, PartialEq)]
pub struct WeatherState {
	/// Dawn hour.
	pub dawn: u8,
	/// Dusk hour.
	pub dusk: u8,
	/// Whether today has thunder.
	pub thunder_day: Flag,
	/// Moon phase.
	pub moon_phase: f32,
	/// Smallest ambient light.
	pub ambient_min: f32,
	/// Largest ambient light.
	pub ambient_max: f32,
	/// Smallest view distance.
	pub view_distance_min: f32,
	/// Largest view distance.
	pub view_distance_max: f32,
	/// Weather name ("sunny").
	pub weather: String,
	/// The erosion clock.
	pub erosion: ErosionClock,
}

impl WeatherState {
	/// Reads the packet.
	pub fn read(r: &mut Reader) -> Result<Self> {
		Ok(Self {
			dawn: r.u8()?,
			dusk: r.u8()?,
			thunder_day: r.flag()?,
			moon_phase: r.f32()?,
			ambient_min: r.f32()?,
			ambient_max: r.f32()?,
			view_distance_min: r.f32()?,
			view_distance_max: r.f32()?,
			weather: r.string()?,
			erosion: ErosionClock {
				epoch_ticks: r.i32()?,
				ticks: r.i32()?,
				epoch: r.i32()?,
				snow: r.u8()?,
				snow_yesterday: r.u8()?,
				time_of_day: r.f32()?,
			},
		})
	}

	/// Writes the packet.
	pub fn write(&self, w: &mut Writer) {
		w.u8(self.dawn);
		w.u8(self.dusk);
		w.flag(self.thunder_day);
		for value in [
			self.moon_phase,
			self.ambient_min,
			self.ambient_max,
			self.view_distance_min,
			self.view_distance_max,
		] {
			w.f32(value);
		}
		w.string(&self.weather);
		w.i32(self.erosion.epoch_ticks);
		w.i32(self.erosion.ticks);
		w.i32(self.erosion.epoch);
		w.u8(self.erosion.snow);
		w.u8(self.erosion.snow_yesterday);
		w.f32(self.erosion.time_of_day);
	}
}

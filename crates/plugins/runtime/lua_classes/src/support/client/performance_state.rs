//! The performance settings the options and the interface read (spec/ui/scaling.md S15, spec/ui/windows-and-widgets.md W21): plain numbers with the
//! clamps their setters apply.

use std::cell::Cell;

/// The frame rate lock until an option sets another (`frameRate`).
const DEFAULT_FRAME_RATE: i32 = 60;
/// The lighting update rate until an option sets another.
const DEFAULT_LIGHTING_FPS: i32 = 15;
/// The view cone opacity until an option sets another; the setter clamps to 0 to 5 (S15).
const DEFAULT_VIEW_CONE_OPACITY: i32 = 3;
const VIEW_CONE_OPACITY_RANGE: (i32, i32) = (0, 5);
/// The fog quality's range (S15).
const FOG_QUALITY_RANGE: (i32, i32) = (0, 2);
/// The puddles quality's valid values: anything outside becomes 0 (S15).
const PUDDLES_QUALITY_RANGE: (i32, i32) = (0, 2);
/// The lighting update rate's range (S15).
const LIGHTING_FPS_RANGE: (i32, i32) = (1, 120);

/// The settings object `getPerformance()` hands out.
#[derive(Debug)]
pub struct PerformanceState {
	pub frame_rate: Cell<i32>,
	pub uncapped: Cell<bool>,
	pub fog_quality: Cell<i32>,
	pub view_cone_opacity: Cell<i32>,
	pub puddles_quality: Cell<i32>,
	pub water_quality: Cell<i32>,
	pub lighting_fps: Cell<i32>,
}

impl Default for PerformanceState {
	fn default() -> Self {
		PerformanceState {
			frame_rate: Cell::new(DEFAULT_FRAME_RATE),
			uncapped: Cell::new(false),
			fog_quality: Cell::new(0),
			view_cone_opacity: Cell::new(DEFAULT_VIEW_CONE_OPACITY),
			puddles_quality: Cell::new(0),
			water_quality: Cell::new(0),
			lighting_fps: Cell::new(DEFAULT_LIGHTING_FPS),
		}
	}
}

impl PerformanceState {
	pub fn set_fog_quality(
		&self,
		value: i32,
	) {
		self.fog_quality.set(value.clamp(FOG_QUALITY_RANGE.0, FOG_QUALITY_RANGE.1));
	}

	pub fn set_view_cone_opacity(
		&self,
		value: i32,
	) {
		self.view_cone_opacity
			.set(value.clamp(VIEW_CONE_OPACITY_RANGE.0, VIEW_CONE_OPACITY_RANGE.1));
	}

	pub fn set_puddles_quality(
		&self,
		value: i32,
	) {
		let valid = (PUDDLES_QUALITY_RANGE.0..=PUDDLES_QUALITY_RANGE.1).contains(&value);
		self.puddles_quality.set(if valid {
			value
		} else {
			0
		});
	}

	pub fn set_lighting_fps(
		&self,
		value: i32,
	) {
		self.lighting_fps.set(value.clamp(LIGHTING_FPS_RANGE.0, LIGHTING_FPS_RANGE.1));
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_setters_clamp_as_the_spec_says() {
		let settings = PerformanceState::default();
		settings.set_fog_quality(9);
		settings.set_view_cone_opacity(-3);
		settings.set_puddles_quality(7);
		settings.set_lighting_fps(500);
		assert_eq!(
			(
				settings.fog_quality.get(),
				settings.view_cone_opacity.get(),
				settings.puddles_quality.get(),
				settings.lighting_fps.get()
			),
			(2, 0, 0, 120)
		);
		settings.water_quality.set(9);
		assert_eq!(settings.water_quality.get(), 9, "the water quality is stored as given");
	}
}

//! One stage of a weather period: its kind, how long it lasts and when it began.

use super::stage_kind::StageKind;

/// A stage of a period. Lengths and times are game hours; `start` is a world age.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WeatherStage {
	pub kind: StageKind,
	pub length_hours: f64,
	pub start_age: f64,
	/// The fog this stage brings on its own (a storm, a blizzard, a tropical storm); 0 when it has none.
	pub fog_strength: f32,
}

impl WeatherStage {
	pub fn end_age(&self) -> f64 {
		self.start_age + self.length_hours
	}

	/// How far into the stage a world age is; above 1 while the stage lasts past its length (the end of a stage is noticed a tick late).
	pub fn progress_unclamped(
		&self,
		age_hours: f64,
	) -> f64 {
		(age_hours - self.start_age) / self.length_hours
	}

	/// How far into the stage a world age is, 0 to 1 (`getLinearT`).
	pub fn linear_progress(
		&self,
		age_hours: f64,
	) -> f64 {
		self.progress_unclamped(age_hours).clamp(0.0, 1.0)
	}

	/// The same progress folded round the middle: 0 up to 1 over the first half, back down over the second (`getParabolicT`).
	pub fn parabolic_progress(
		&self,
		age_hours: f64,
	) -> f64 {
		let progress = self.linear_progress(age_hours);
		if progress < 0.5 {
			2.0 * progress
		} else {
			2.0 - 2.0 * progress
		}
	}
}

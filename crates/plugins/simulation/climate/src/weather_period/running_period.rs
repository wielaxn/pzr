//! A weather period while it runs: its stages, where it is in them and the strength, noise and rain of the moment (spec weather WP7 to WP9).

use crate::logic::hump::cosine_blend;
use crate::logic::simplex_noise::simplex_noise;

use super::cloud_tint::CloudTint;
use super::front_type::FrontType;
use super::period_plan::PeriodPlan;
use super::stage_kind::StageKind;
use super::stage_shape::{stage_end_value, stage_target, strength_in_stage};
use super::weather_stage::WeatherStage;

/// The weather noise is read at this second coordinate of the noise plane (WP9).
const WEATHER_NOISE_ROW: f64 = 24_000.0;
/// How much of the front strength the quiet noise level is made of.
const NOISE_FRONT_SHARE: f32 = 0.3;
/// The rain threshold: the noise must pass this for rain to fall, less when the front is stronger (WP9).
const RAIN_THRESHOLD_BASE: f32 = 0.35;
const RAIN_THRESHOLD_FRONT_SHARE: f32 = 0.2;
/// The push on the noise in a heavy stage reaches this share of the front strength in the middle of the stage.
const PUSH_FRONT_SHARE: f32 = 0.5;
/// The push rises and falls over this share of the stage at each end.
const PUSH_EDGE_PROGRESS: f64 = 0.1;

/// What happened to the period at a tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StageChange {
	/// The tick stayed in the same stage.
	None,
	/// A stage ended and the next began.
	NextStage,
	/// The last stage ended: the period is over.
	Ended,
}

/// The state of the weather period (`getWeatherPeriod()`).
#[derive(Debug, Clone, PartialEq)]
pub struct WeatherPeriod {
	running: bool,
	front: FrontType,
	front_strength: f32,
	front_wind_angle_degrees: f32,
	stages: Vec<WeatherStage>,
	current: usize,
	entry_strength: f32,
	tint: CloudTint,
	current_strength: f32,
	rain_threshold: f32,
	weather_noise: f32,
	precipitation: f32,
}

impl Default for WeatherPeriod {
	fn default() -> Self {
		WeatherPeriod {
			running: false,
			front: FrontType::None,
			front_strength: 0.0,
			front_wind_angle_degrees: 0.0,
			stages: Vec::new(),
			current: 0,
			entry_strength: 0.0,
			tint: CloudTint::default(),
			current_strength: 0.0,
			rain_threshold: 0.0,
			weather_noise: 0.0,
			precipitation: 0.0,
		}
	}
}

impl WeatherPeriod {
	/// A period laid out from a plan, not yet running (the forecast's dummy periods are these).
	pub fn laid_out(
		plan: PeriodPlan,
		front: FrontType,
		front_strength: f32,
		wind_angle_degrees: f32,
	) -> WeatherPeriod {
		WeatherPeriod {
			front,
			front_strength,
			front_wind_angle_degrees: wind_angle_degrees,
			stages: plan.stages,
			tint: plan.tint,
			rain_threshold: RAIN_THRESHOLD_BASE - RAIN_THRESHOLD_FRONT_SHARE * front_strength,
			..WeatherPeriod::default()
		}
	}

	/// Starts the laid-out period: it runs from its first stage.
	pub fn begin(&mut self) {
		self.running = true;
		self.current = 0;
		self.entry_strength = 0.0;
		self.current_strength = 0.0;
	}

	/// Stops the period at once (by hand or by the forecast's recycling).
	pub fn stop(&mut self) {
		self.running = false;
		self.current_strength = 0.0;
		self.weather_noise = 0.0;
		self.precipitation = 0.0;
	}

	pub fn is_running(&self) -> bool {
		self.running
	}

	pub fn front(&self) -> FrontType {
		self.front
	}

	/// The strength of the front that made the period (`getTotalStrength`).
	pub fn front_strength(&self) -> f32 {
		self.front_strength
	}

	/// The period's wind angle in degrees: the front wind of the tick before it started (WP4).
	pub fn wind_angle_degrees(&self) -> f32 {
		self.front_wind_angle_degrees
	}

	pub fn stages(&self) -> &[WeatherStage] {
		&self.stages
	}

	pub fn tint(&self) -> CloudTint {
		self.tint
	}

	/// The stage the period is in; none when it is not running.
	pub fn current_stage(&self) -> Option<&WeatherStage> {
		self.running.then(|| self.stages.get(self.current)).flatten()
	}

	pub fn current_stage_index(&self) -> Option<usize> {
		self.running.then_some(self.current)
	}

	/// The strength of the period now, 0 to 1 (`getCurrentStrength`).
	pub fn current_strength(&self) -> f32 {
		self.current_strength
	}

	pub fn rain_threshold(&self) -> f32 {
		self.rain_threshold
	}

	/// The slow noise that makes the rain come and go (`getWeatherNoise`).
	pub fn weather_noise(&self) -> f32 {
		self.weather_noise
	}

	/// The precipitation the period asks for (`getPrecipitationFinal`).
	pub fn precipitation(&self) -> f32 {
		self.precipitation
	}

	/// The hours the stages last altogether (`getDuration`).
	pub fn duration_hours(&self) -> f64 {
		self.stages.iter().map(|stage| stage.length_hours).sum()
	}

	/// How far through all its stages the period is, 0 to 1 (`getTotalProgress`).
	pub fn total_progress(
		&self,
		age_hours: f64,
	) -> f32 {
		let (Some(first), Some(last)) = (self.stages.first(), self.stages.last()) else {
			return 0.0;
		};
		let span = last.end_age() - first.start_age;
		((age_hours - first.start_age) / span).clamp(0.0, 1.0) as f32
	}

	pub fn has_kind(
		&self,
		matches: impl Fn(StageKind) -> bool,
	) -> bool {
		self.stages.iter().any(|stage| matches(stage.kind))
	}

	/// Whether the period has a stage of the kind (`hasStorm`, `hasBlizzard`, ...).
	pub fn has_stage_of(
		&self,
		kind: StageKind,
	) -> bool {
		self.has_kind(|stage| stage == kind)
	}

	/// Whether the current stage is over at this world age. The caller fires the stage event while the old stage is still current, and
	/// then calls [`WeatherPeriod::change_stage`] (WP7, WP13).
	pub fn stage_is_over(
		&self,
		age_hours: f64,
	) -> bool {
		self.current_stage().is_some_and(|stage| age_hours >= stage.end_age())
	}

	/// Leaves the stage that is over: the next begins at `age_hours`, or the period ends after the last.
	pub fn change_stage(
		&mut self,
		age_hours: f64,
	) -> StageChange {
		let Some(stage) = self.stages.get(self.current).copied() else {
			self.stop();
			return StageChange::Ended;
		};
		if self.current + 1 >= self.stages.len() {
			self.stop();
			return StageChange::Ended;
		}
		self.entry_strength = self.end_value_of(self.current, stage.kind);
		self.current += 1;
		self.stages[self.current].start_age = age_hours;
		StageChange::NextStage
	}

	fn end_value_of(
		&self,
		index: usize,
		kind: StageKind,
	) -> f32 {
		let next = self.stages.get(index + 1).map(|stage| stage.kind);
		stage_end_value(kind, self.front_strength, next)
	}

	/// Works out the strength, the weather noise and the precipitation at this world age, in the current stage.
	pub fn update_values(
		&mut self,
		age_hours: f64,
	) {
		let Some(stage) = self.current_stage().copied() else {
			return;
		};
		let progress = stage.linear_progress(age_hours);
		let target = stage_target(stage.kind, self.front_strength);
		let end = self.end_value_of(self.current, stage.kind);
		self.current_strength =
			strength_in_stage(stage.kind, progress, self.entry_strength, target, end);
		self.weather_noise = self.noise_at(age_hours, &stage, stage.progress_unclamped(age_hours));
		self.precipitation = self.precipitation_of_noise();
	}

	/// WP9: the noise level, pushed up in the heavy stages by a share that rises and falls over the stage's first and last tenths. The ramp
	/// is not held to the stage: a stage that lasts past its length goes on along the cosine (measured: the push comes back up).
	fn noise_at(
		&self,
		age_hours: f64,
		stage: &WeatherStage,
		progress: f64,
	) -> f32 {
		let front = self.front_strength;
		let raw = simplex_noise(age_hours, WEATHER_NOISE_ROW) as f32;
		let level =
			((NOISE_FRONT_SHARE * front + raw * (1.0 - NOISE_FRONT_SHARE * front)) + 1.0) / 2.0;
		if !stage.kind.pushes_weather_noise() {
			return level;
		}
		let push = push_share(progress) * PUSH_FRONT_SHARE * front;
		push + level * (1.0 - push)
	}

	fn precipitation_of_noise(&self) -> f32 {
		if self.weather_noise <= self.rain_threshold {
			return 0.0;
		}
		(self.weather_noise - self.rain_threshold) / (1.0 - self.rain_threshold)
			* self.current_strength
	}

	/// The stage's progress and its folded form for the channel rules, 0 outside a stage.
	pub fn stage_progress(
		&self,
		age_hours: f64,
	) -> (f64, f64) {
		self.current_stage().map_or((0.0, 0.0), |stage| {
			(stage.linear_progress(age_hours), stage.parabolic_progress(age_hours))
		})
	}
}

/// 0 at the ends of a stage and 1 in its middle: the cosine ramps over the first and last tenth.
fn push_share(progress: f64) -> f32 {
	if progress < PUSH_EDGE_PROGRESS {
		cosine_blend(progress / PUSH_EDGE_PROGRESS, 0.0, 1.0) as f32
	} else if progress > 1.0 - PUSH_EDGE_PROGRESS {
		cosine_blend((progress - (1.0 - PUSH_EDGE_PROGRESS)) / PUSH_EDGE_PROGRESS, 1.0, 0.0) as f32
	} else {
		1.0
	}
}

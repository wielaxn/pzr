//! The stage list of a weather period (spec weather WP5 and WP6): laid out once, when the period starts, from the front and the date.
//!
//! The draws follow the stock's order so that a world's forecast equals the stock's (QUESTIONS sim.weather.draworder.001, default chosen
//! by the lead 2026-11-15, owner review pending).

use crate::logic::java_random::JavaRandom;

use super::cloud_tint::CloudTint;
use super::front_type::FrontType;
use super::period_request::PeriodRequest;
use super::period_seed::generator_for_date;
use super::season_chances::{
	SeasonChances, blizzard_percent, rain_option_length_factor, season_tint,
};
use super::stage_kind::StageKind;
use super::weather_stage::WeatherStage;

/// The shortest a stage can be before the season and option factors, in hours.
const MIN_STAGE_HOURS: f32 = 1.0;
const TROPICAL_STRENGTH_ABOVE: f32 = 0.75;
const STORM_STRENGTH_ABOVE: f32 = 0.5;
const PERCENT: f32 = 100.0;
const STORM_OWN_FOG_PERCENT: i32 = 33;
const STORM_FOG_BASE: f32 = 0.1;
const STORM_FOG_SPREAD: f32 = 0.4;
const BLIZZARD_FOG_BASE: f32 = 0.55;
const BLIZZARD_FOG_SPREAD: f32 = 0.2;
const TROPICAL_FOG_BASE: f32 = 0.6;
const TROPICAL_FOG_SPREAD: f32 = 0.4;
/// The warm-to-cold length goal, in hours before the front strength, as a draw range.
const WARM_GOAL_HOURS: (f32, f32) = (24.0, 48.0);
const COLD_GOAL_HOURS: (f32, f32) = (12.0, 24.0);
/// The chance, in percent, that a gap (clearing and pause) follows a stage: drawn in this range, again after each gap.
const GAP_CHANCE_PERCENT: (f32, f32) = (30.0, 60.0);

/// The stages of a period and the tint of its clouds.
#[derive(Debug, Clone, PartialEq)]
pub struct PeriodPlan {
	pub stages: Vec<WeatherStage>,
	pub tint: CloudTint,
}

/// The kinds of the period before its ordinary stages are added.
struct SpecialWeather {
	tropical: bool,
	blizzard: bool,
	storm: bool,
}

/// The draws of one period, with the helpers every rule shares.
struct Draws {
	random: JavaRandom,
	front_strength: f32,
}

impl Draws {
	/// A uniform number from `low` up to `high` (no draw when they are equal).
	fn between(
		&mut self,
		low: f32,
		high: f32,
	) -> f32 {
		if low == high {
			return low;
		}
		low + self.random.next_float() * (high - low)
	}

	/// `base` plus a draw of up to `spread` times the front strength.
	fn base_plus_share(
		&mut self,
		base: f32,
		spread: f32,
	) -> f32 {
		base + self.between(0.0, spread * self.front_strength)
	}

	fn chance_percent(
		&mut self,
		percent: f32,
	) -> bool {
		self.between(0.0, PERCENT) < percent
	}

	/// A stage; a storm, blizzard or tropical stage draws its own fog strength.
	fn stage(
		&mut self,
		kind: StageKind,
		length_hours: f32,
	) -> WeatherStage {
		WeatherStage {
			kind,
			length_hours: f64::from(length_hours.max(MIN_STAGE_HOURS)),
			start_age: 0.0,
			fog_strength: self.own_fog(kind),
		}
	}

	fn own_fog(
		&mut self,
		kind: StageKind,
	) -> f32 {
		match kind {
			StageKind::Storm | StageKind::IntroStorm => {
				if self.random.next_int(100) < STORM_OWN_FOG_PERCENT {
					STORM_FOG_BASE + self.between(0.0, STORM_FOG_SPREAD)
				} else {
					0.0
				}
			}
			StageKind::Blizzard => BLIZZARD_FOG_BASE + self.between(0.0, BLIZZARD_FOG_SPREAD),
			StageKind::TropicalStorm => TROPICAL_FOG_BASE + self.between(0.0, TROPICAL_FOG_SPREAD),
			_ => 0.0,
		}
	}
}

/// WP5 and WP6: the stage list a front of this strength makes on this date.
pub fn plan_period(request: &PeriodRequest) -> PeriodPlan {
	let offsets = request.offsets;
	let mut draws = Draws {
		random: generator_for_date(request.date, offsets.a, offsets.b),
		front_strength: request.front_strength,
	};
	let chances = SeasonChances::of_season(request.season_id);
	let blizzard = blizzard_percent(request.season_id, request.day_mean_temperature);
	let colour_draw = draws.between(0.0, PERCENT);
	let mut tint = season_tint(request.season_id, colour_draw);
	let (mut stages, goal_hours) = if request.front == FrontType::WarmToCold {
		warm_to_cold_stages(&mut draws, &chances, blizzard, &mut tint)
	} else {
		cold_to_warm_stages(&mut draws, &mut tint)
	};
	shuffle(&mut draws.random, &mut stages);
	let _ = goal_hours;
	let ordered = lay_out(&mut draws, stages);
	let length_factor =
		f64::from(chances.length_factor * rain_option_length_factor(request.rain_option));
	PeriodPlan {
		stages: with_times(ordered, length_factor, request.start_age_hours),
		tint,
	}
}

/// The special stages and the ordinary ones up to the length goal of a warm-to-cold front.
fn warm_to_cold_stages(
	draws: &mut Draws,
	chances: &SeasonChances,
	blizzard_percent: f32,
	tint: &mut CloudTint,
) -> (Vec<WeatherStage>, f32) {
	let special = pick_special_weather(draws, chances, blizzard_percent);
	let goal = draws.between(WARM_GOAL_HOURS.0, WARM_GOAL_HOURS.1) * draws.front_strength;
	let mut stages = Vec::new();
	if special.tropical {
		add_tropical_stages(draws, &mut stages);
		*tint = CloudTint::Tropical;
	} else if special.blizzard {
		let length = draws.base_plus_share(24.0, 24.0);
		stages.push(draws.stage(StageKind::Blizzard, length));
		*tint = CloudTint::Blizzard;
	} else if special.storm {
		add_storm_stages(draws, &mut stages);
	}
	let mut total = stages.iter().fold(0.0_f32, |sum, stage| sum + stage.length_hours as f32);
	while total < goal {
		let stage = warm_ordinary_stage(draws);
		total += stage.length_hours as f32;
		stages.push(stage);
	}
	(stages, goal)
}

fn pick_special_weather(
	draws: &mut Draws,
	chances: &SeasonChances,
	blizzard_percent: f32,
) -> SpecialWeather {
	let strength = draws.front_strength;
	let mut weather = SpecialWeather {
		tropical: false,
		blizzard: false,
		storm: false,
	};
	if strength > TROPICAL_STRENGTH_ABOVE {
		if chances.tropical_percent > 0.0 && draws.chance_percent(chances.tropical_percent) {
			weather.tropical = true;
		} else if blizzard_percent > 0.0 && draws.chance_percent(blizzard_percent) {
			weather.blizzard = true;
		}
	}
	if !weather.blizzard
		&& !weather.tropical
		&& strength > STORM_STRENGTH_ABOVE
		&& chances.storm_percent > 0.0
		&& draws.chance_percent(chances.storm_percent)
	{
		weather.storm = true;
	}
	weather
}

fn add_tropical_stages(
	draws: &mut Draws,
	stages: &mut Vec<WeatherStage>,
) {
	let length = draws.base_plus_share(8.0, 16.0);
	stages.push(draws.stage(StageKind::TropicalStorm, length));
	for percent in [60.0, 30.0] {
		if draws.chance_percent(percent * draws.front_strength) {
			let length = draws.base_plus_share(5.0, 5.0);
			stages.push(draws.stage(StageKind::Storm, length));
		}
	}
}

fn add_storm_stages(
	draws: &mut Draws,
	stages: &mut Vec<WeatherStage>,
) {
	let first_length = draws.base_plus_share(5.0, 5.0);
	stages.push(draws.stage(StageKind::Storm, first_length));
	for (percent, base, spread) in
		[(70.0, 4.0, 4.0), (50.0, 4.0, 4.0), (25.0, 4.0, 3.0), (12.5, 4.0, 2.0)]
	{
		if draws.chance_percent(percent * draws.front_strength) {
			let length = draws.base_plus_share(base, spread);
			stages.push(draws.stage(StageKind::Storm, length));
		}
	}
}

/// 10 percent moderate rain, 30 percent showers, 60 percent heavy rain.
fn warm_ordinary_stage(draws: &mut Draws) -> WeatherStage {
	match draws.random.next_int(10) {
		0 => {
			let length = draws.base_plus_share(1.0, 3.0);
			draws.stage(StageKind::Moderate, length)
		}
		1..=3 => {
			let length = draws.base_plus_share(2.0, 4.0);
			draws.stage(StageKind::Showers, length)
		}
		_ => {
			let length = draws.base_plus_share(2.0, 4.0);
			draws.stage(StageKind::HeavyPrecip, length)
		}
	}
}

/// A cold-to-warm front: only mild stages, 10 percent showers, 40 percent drizzle, 50 percent moderate rain.
fn cold_to_warm_stages(
	draws: &mut Draws,
	tint: &mut CloudTint,
) -> (Vec<WeatherStage>, f32) {
	if *tint == CloudTint::Reddish {
		*tint = if draws.chance_percent(50.0) {
			CloudTint::Blueish
		} else {
			CloudTint::Purplish
		};
	}
	let goal = draws.between(COLD_GOAL_HOURS.0, COLD_GOAL_HOURS.1) * draws.front_strength;
	let mut stages = Vec::new();
	let mut total = 0.0_f32;
	while total < goal {
		let kind = match draws.random.next_int(10) {
			0 => StageKind::Showers,
			1..=4 => StageKind::Drizzle,
			_ => StageKind::Moderate,
		};
		let length = draws.base_plus_share(2.0, 3.0);
		let stage = draws.stage(kind, length);
		total += stage.length_hours as f32;
		stages.push(stage);
	}
	(stages, goal)
}

/// The shuffle of the JDK's documented algorithm: from the end, each place swaps with a drawn earlier one.
fn shuffle(
	random: &mut JavaRandom,
	stages: &mut [WeatherStage],
) {
	for end in (2..=stages.len()).rev() {
		let other = random.next_int(end as i32) as usize;
		stages.swap(end - 1, other);
	}
}

/// WP6: the start-up first, a clearing and a pause after a stage with a drawn chance, and a final clearing unless a pause ends the list.
fn lay_out(
	draws: &mut Draws,
	stages: Vec<WeatherStage>,
) -> Vec<WeatherStage> {
	let mut chance = draws.between(GAP_CHANCE_PERCENT.0, GAP_CHANCE_PERCENT.1);
	let start_length = draws.base_plus_share(1.0, 2.0);
	let mut list = vec![draws.stage(StageKind::Start, start_length)];
	let count = stages.len();
	for (index, stage) in stages.into_iter().enumerate() {
		list.push(stage);
		if index + 1 < count && draws.chance_percent(chance) {
			let clearing_length = draws.base_plus_share(1.0, 2.0);
			list.push(draws.stage(StageKind::Clearing, clearing_length));
			let pause_length = draws.base_plus_share(1.0, 3.0);
			list.push(draws.stage(StageKind::Intermezzo, pause_length));
			chance = draws.between(GAP_CHANCE_PERCENT.0, GAP_CHANCE_PERCENT.1);
		}
	}
	if list.last().map(|stage| stage.kind) != Some(StageKind::Intermezzo) {
		let final_length = draws.base_plus_share(2.0, 3.0);
		list.push(draws.stage(StageKind::Clearing, final_length));
	}
	list
}

/// Every length times the season and option factor, and the stages one after the other from the start age.
fn with_times(
	mut stages: Vec<WeatherStage>,
	length_factor: f64,
	start_age_hours: f64,
) -> Vec<WeatherStage> {
	let mut age = start_age_hours;
	for stage in &mut stages {
		stage.length_hours *= length_factor;
		stage.start_age = age;
		age += stage.length_hours;
	}
	stages
}

/// WP12: the period of one stage by hand: a start-up, the stage and a clearing. The tint is the default one: the stage brings no tint of
/// its own (QUESTIONS sim.weather.custom.tint.001).
pub fn plan_custom_period(
	kind: StageKind,
	stage_hours: f32,
	frame_hours: f32,
	start_age_hours: f64,
) -> PeriodPlan {
	let stage = |kind, hours: f32| WeatherStage {
		kind,
		length_hours: f64::from(hours),
		start_age: 0.0,
		fog_strength: 0.0,
	};
	let stages = vec![
		stage(StageKind::Start, frame_hours),
		stage(kind, stage_hours),
		stage(StageKind::Clearing, frame_hours),
	];
	PeriodPlan {
		stages: with_times(stages, 1.0, start_age_hours),
		tint: CloudTint::default(),
	}
}

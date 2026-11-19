//! A year of weather against the stock's hourly rows (probe `w1_year_*`, spec weather WP1 to WP11): the manager is updated at the probe's
//! ten-minute ticks and read at the first tick of each game hour. Run with `TZ=America/New_York` (the stock's front strength counts days on the
//! host's calendar, and the runs were made in US/Eastern).

mod support;

use pz_climate::logic::day_calendar::{ClockMoment, DayCalendar, date_after_days};
use pz_climate::logic::noise_offsets::NoiseOffsets;
use pz_climate::types::clock_reading::ClockReading;
use pz_climate::types::climate_settings::ClimateSettings;
use pz_climate::types::float_channel_id::FloatChannelId;
use pz_climate::weather_period::front_type::FrontType;
use pz_climate::weather_period::period_channels::{FogQuality, NaturalValues, period_overrides};
use pz_climate::weather_period::period_generation::{DaySeason, FrontTick, WorldWeather, period_for_front};
use pz_climate::weather_period::running_period::WeatherPeriod;
use pz_climate::weather_period::weather_event::{PeriodRef, WeatherEventKind};
use pz_climate::ClimateManager;
use pz_core::CalendarDate;
use serde_json::Value;

/// The world age is the hour of the day less 7 (spec O9, for hours after 07:00 of the first day).
const AGE_TO_CLOCK_HOURS: f64 = 7.0;
const STRENGTH_TOLERANCE: f64 = 4e-3;
const NOISE_TOLERANCE: f64 = 3e-3;

fn number(
	row: &Value,
	key: &str,
) -> f64 {
	row[key].as_f64().unwrap_or_else(|| panic!("the row has no {key}"))
}

fn reading_at(
	start: CalendarDate,
	age: f64,
) -> ClockReading {
	let clock_hours = age + AGE_TO_CLOCK_HOURS;
	let days = (clock_hours / 24.0).floor();
	ClockReading {
		date: date_after_days(start, days as i32),
		hour_of_day: clock_hours - days * 24.0,
		age_hours: age,
	}
}

#[derive(Default)]
struct Tally {
	rows: usize,
	running_equal: usize,
	stage_equal: usize,
	strength_equal: usize,
	strength_rows: usize,
	threshold_equal: usize,
	noise_equal: usize,
	noise_rows: usize,
	precipitation_equal: usize,
	snow_equal: usize,
	snow_rows: usize,
	calm_rows: usize,
	fog_equal: usize,
	view_equal: usize,
	intensity_equal: usize,
}

/// The probe's tick in hours: it asks for ten game minutes but its clock gives a little more; six ticks make the usual gap between two
/// hourly rows (the median of the gaps of about an hour).
fn probe_tick_hours(hourly: &[&Value]) -> f64 {
	let mut gaps: Vec<f64> = hourly
		.windows(2)
		.map(|pair| number(pair[1], "age") - number(pair[0], "age"))
		.filter(|gap| *gap > 0.9)
		.collect();
	gaps.sort_by(f64::total_cmp);
	gaps[gaps.len() / 2] / 6.0
}

fn run(run_id: &str) -> Option<(Tally, usize, usize)> {
	let rows = support::golden_rows(run_id)?;
	let setup = rows.iter().find(|row| row["tag"] == "setup")?;
	let offset = |at: usize| setup["offsets"][at].as_f64().expect("an offset");
	let offsets = NoiseOffsets {
		a: offset(0),
		b: offset(1),
		c: offset(2),
		d: offset(3),
	};
	let mut manager = ClimateManager::new(offsets);
	manager.set_settings(ClimateSettings {
		rain: number(setup, "rain") as u8,
		temperature: number(setup, "temperature") as u8,
		..ClimateSettings::default()
	});
	let start = CalendarDate {
		year: setup["start"][0].as_i64().unwrap() as i32,
		month: setup["start"][1].as_i64().unwrap() as i32,
		day: setup["start"][2].as_i64().unwrap() as i32,
	};
	let first_age = setup["start"][3].as_f64().unwrap() - AGE_TO_CLOCK_HOURS;
	let hourly: Vec<&Value> = rows.iter().filter(|row| row["tag"] == "h").collect();
	let last_age = number(hourly.last()?, "age");
	let tick_hours = probe_tick_hours(&hourly);
	let (mut tally, mut starts, mut stops) = (Tally::default(), 0, 0);
	let mut next = 0;
	let mut age = first_age;
	// The probe's ticks drift a little in its 32-bit clock: every hourly row sets the phase again.
	while age <= last_age + 0.01 {
		manager.update(&reading_at(start, age));
		for event in manager.take_weather_events() {
			if event.period == PeriodRef::Real {
				starts += usize::from(event.kind == WeatherEventKind::PeriodStart);
				stops += usize::from(event.kind == WeatherEventKind::PeriodStage);
			}
		}
		let Some(row) = hourly.get(next) else {
			break;
		};
		let row_age = number(row, "age");
		if row_age < age - tick_hours / 2.0 {
			next += 1;
			continue;
		}
		if (age - row_age).abs() < tick_hours / 2.0 {
			next += 1;
			compare_row(&manager, row, &mut tally);
			age = row_age;
		}
		age += tick_hours;
	}
	Some((tally, starts, stops))
}

fn compare_row(
	manager: &ClimateManager,
	row: &Value,
	tally: &mut Tally,
) {
	let weather = manager.weather();
	let running = row["run"].as_bool().unwrap_or(false);
	tally.rows += 1;
	tally.running_equal += usize::from(weather.is_running() == running);
	let snowing_rule_applies = !running;
	if snowing_rule_applies {
		tally.snow_rows += 1;
		tally.snow_equal += usize::from(manager.snow().final_value() == row["isSnow"].as_bool().unwrap_or(false));
	}
	if !running && !weather.is_running() {
		tally.calm_rows += 1;
		tally.fog_equal += usize::from((f64::from(manager.value(FloatChannelId::FogIntensity)) - number(row, "fog")).abs() < 5e-3);
		tally.view_equal += usize::from((f64::from(manager.value(FloatChannelId::ViewDistance)) - number(row, "view")).abs() < 0.5);
		tally.intensity_equal += usize::from((f64::from(manager.value(FloatChannelId::GlobalLightIntensity)) - number(row, "glob")).abs() < 5e-3);
	}
	if !(running && weather.is_running()) {
		return;
	}
	let stage = weather.current_stage().map(|stage| i64::from(stage.kind.id()));
	tally.stage_equal += usize::from(stage == row["stage"].as_i64());
	tally.strength_rows += 1;
	tally.strength_equal +=
		usize::from((f64::from(weather.current_strength()) - number(row, "pstr")).abs() < STRENGTH_TOLERANCE);
	tally.threshold_equal += usize::from((f64::from(weather.rain_threshold()) - number(row, "pthr")).abs() < 1e-3);
	tally.noise_rows += 1;
	tally.noise_equal +=
		usize::from((f64::from(weather.weather_noise()) - number(row, "pnoise")).abs() < NOISE_TOLERANCE);
	tally.precipitation_equal += usize::from(
		(f64::from(manager.value(FloatChannelId::PrecipitationIntensity)) - number(row, "precip")).abs() < NOISE_TOLERANCE,
	);
}

#[test]
fn a_year_of_weather_follows_the_stock_hour_by_hour() {
	let mut any = false;
	for run_id in ["w1_year_r3a", "w1_year_r3c"] {
		let Some((tally, starts, stage_events)) = run(run_id) else {
			eprintln!("skipped: no {run_id} golden run");
			continue;
		};
		any = true;
		eprintln!(
			"{run_id}: rows {}, running equal {}, stage equal {}/{}, strength equal {}/{}, threshold {}, noise {}/{}, precipitation {}, snow flag {}/{}; real starts {}, stage events {}",
			tally.rows,
			tally.running_equal,
			tally.stage_equal,
			tally.strength_rows,
			tally.strength_equal,
			tally.strength_rows,
			tally.threshold_equal,
			tally.noise_equal,
			tally.noise_rows,
			tally.precipitation_equal,
			tally.snow_equal,
			tally.snow_rows,
			starts,
			stage_events
		);
		// The probe's ticks are uneven and the stock notices the end of a stage a tick or two late, so a whole year differs at the ends of
		// periods: the starts are exact (the same periods begin), the running flag agrees in 97 percent of the hours.
		let golden_starts = real_start_events(&support::golden_rows(run_id).expect("the run")).len();
		assert_eq!(starts, golden_starts, "real period starts");
		eprintln!(
			"{run_id}: hours without a period {}: fog equal {}, view distance equal {}, global light intensity equal {}",
			tally.calm_rows, tally.fog_equal, tally.view_equal, tally.intensity_equal
		);
		// The view distance and the intensity read the natural wind, whose fit to the stock is 88 percent (calendar-climate C4.5), and the fitted
		// dawn and dusk (D282); the exact rules are the gates of sky_against_the_stock.
		for (name, equal, percent) in [
			("fog", tally.fog_equal, 97),
			("view distance", tally.view_equal, 90),
			("global light intensity", tally.intensity_equal, 75),
		] {
			assert!(equal * 100 >= tally.calm_rows * percent, "{name}: {equal}/{}", tally.calm_rows);
		}
		assert!(tally.running_equal * 100 >= tally.rows * 97, "running flag {}/{}", tally.running_equal, tally.rows);
	}
	let _ = any;
}

fn real_start_events(rows: &[Value]) -> Vec<&Value> {
	let mut starts = Vec::new();
	let mut pending: Option<&Value> = None;
	let mut was_running = false;
	for row in rows {
		match (row["tag"].as_str(), row["ev"].as_str()) {
			(Some("ev"), Some("start")) => match row["real"].as_bool() {
				Some(true) => starts.push(row),
				None => pending = Some(row),
				Some(false) => {}
			},
			(Some("h"), _) => {
				let running = row["run"].as_bool().unwrap_or(false);
				if running && !was_running {
					starts.extend(pending);
				}
				pending = None;
				was_running = running;
			}
			_ => {}
		}
	}
	starts
}

fn front_tick(start: &Value) -> FrontTick {
	let time_of_day = number(start, "tod");
	FrontTick {
		age_hours: number(start, "age"),
		moment: ClockMoment {
			year: number(start, "year") as i32,
			month: number(start, "month") as i32,
			day: number(start, "day") as i32 + 1,
			hour: time_of_day.floor() as i32,
			minute: ((time_of_day - time_of_day.floor()) * 60.0 + 1e-6).floor() as i32,
		},
		wind_angle_degrees: number(start, "angle") as f32,
	}
}

/// Calls `visit` for every hourly row of a running period, with the period replayed to that hour: each stage entered at the age the stock's own
/// events say (the stock notices the end of a stage a tick or two late, which a replay of the lengths alone cannot know).
fn replay_running_hours(
	run_id: &str,
	mut visit: impl FnMut(&WeatherPeriod, &Value, f64),
) -> Option<()> {
	let rows = support::golden_rows(run_id)?;
	let setup = rows.iter().find(|row| row["tag"] == "setup")?;
	let offset = |at: usize| setup["offsets"][at].as_f64().expect("an offset");
	let world = WorldWeather {
		offsets: NoiseOffsets {
			a: offset(0),
			b: offset(1),
			c: offset(2),
			d: offset(3),
		},
		rain_option: number(setup, "rain") as u8,
		calendar: DayCalendar::HostZone,
	};
	let starts = real_start_events(&rows);
	let stage_ages: Vec<f64> = rows
		.iter()
		.filter(|row| row["tag"] == "ev" && row["ev"] == "stage")
		.map(|row| number(row, "age"))
		.collect();
	let hourly: Vec<&Value> =
		rows.iter().filter(|row| row["tag"] == "h" && row["run"] == true).collect();
	for (index, start) in starts.iter().enumerate() {
		let from = number(start, "age");
		let until = starts.get(index + 1).map_or(f64::INFINITY, |next| number(next, "age"));
		let changes: Vec<f64> =
			stage_ages.iter().copied().filter(|age| *age > from && *age < until).collect();
		let season = DaySeason {
			id: number(start, "season") as u8,
			mean_temperature: number(start, "mean") as f32,
		};
		let front = FrontType::from_sign(number(start, "front") as i32);
		let period = period_for_front(front, &world, &front_tick(start), &season)?;
		for row in hourly.iter().filter(|row| (from..until).contains(&number(row, "age"))) {
			let age = number(row, "age");
			let entered = changes.iter().filter(|change| **change <= age + 1e-6).count();
			if entered >= period.stages().len() {
				continue;
			}
			let mut replay = period.clone();
			replay.begin();
			changes[..entered].iter().for_each(|change| {
				replay.change_stage(*change);
			});
			replay.update_values(age);
			visit(&replay, row, age);
		}
	}
	Some(())
}

// ledger: sim.weather.stages.001, sim.weather.precip.001
#[test]
fn the_strength_noise_and_rain_follow_the_stock_given_its_stage_times() {
	for run_id in ["w1_year_r3a", "w1_year_r3c"] {
		let (mut hours, mut strength, mut noise, mut noise_hours, mut rain) = (0, 0, 0, 0, 0);
		let found = replay_running_hours(run_id, |replay, row, _age| {
			hours += 1;
			strength += usize::from(
				(f64::from(replay.current_strength()) - number(row, "pstr")).abs() < STRENGTH_TOLERANCE,
			);
			if !replay.current_stage().is_some_and(|stage| stage.kind.pushes_weather_noise()) {
				noise_hours += 1;
				noise += usize::from(
					(f64::from(replay.weather_noise()) - number(row, "pnoise")).abs() < NOISE_TOLERANCE,
				);
			}
			rain += usize::from(
				(f64::from(replay.precipitation()) - number(row, "pfinal")).abs() < NOISE_TOLERANCE,
			);
		});
		if found.is_none() {
			eprintln!("skipped: no {run_id} golden run");
			continue;
		}
		eprintln!(
			"{run_id}: running hours {hours}, strength equal {strength}, noise (stages without a push) {noise}/{noise_hours}, precipitation {rain}"
		);
		assert_eq!(strength, hours, "strength");
		assert_eq!(noise, noise_hours, "weather noise");
		assert_eq!(rain, hours, "precipitation");
	}
}

// ledger: sim.weather.channels.001
/// The channels a period overrides, with the stock's rows of the run that kept the channels' internal values (`w1_year_r3g`): the final value of
/// each equals the stock's (spec weather WP10, 2,454 to 2,495 samples per channel within 3e-3).
#[test]
fn the_period_overrides_give_the_stocks_channel_values() {
	const RUN: &str = "w1_year_r3g";
	const CHANNELS: [(FloatChannelId, &str); 9] = [
		(FloatChannelId::PrecipitationIntensity, "precip"),
		(FloatChannelId::CloudIntensity, "cloud"),
		(FloatChannelId::GlobalLightIntensity, "glob"),
		(FloatChannelId::Desaturation, "desat"),
		(FloatChannelId::Temperature, "temp"),
		(FloatChannelId::Ambient, "amb"),
		(FloatChannelId::DaylightStrength, "day"),
		(FloatChannelId::WindIntensity, "wind"),
		(FloatChannelId::WindAngleIntensity, "windAngI"),
	];
	let mut equal = [0_usize; CHANNELS.len()];
	let mut hours = 0;
	let found = replay_running_hours(RUN, |replay, row, age| {
		hours += 1;
		let internal = |id: FloatChannelId| row["internal"][id.index()].as_f64().unwrap_or(0.0) as f32;
		let natural = NaturalValues {
			night_strength: internal(FloatChannelId::NightStrength),
			cloud_intensity: internal(FloatChannelId::CloudIntensity),
			temperature: internal(FloatChannelId::Temperature),
		};
		let overrides = period_overrides(replay, age, &natural, FogQuality(0));
		for (slot, (id, key)) in CHANNELS.iter().enumerate() {
			let natural_value = internal(*id);
			let wanted = match id {
				FloatChannelId::PrecipitationIntensity => overrides.precipitation,
				FloatChannelId::CloudIntensity => overrides.cloud,
				FloatChannelId::GlobalLightIntensity => overrides.global_light_intensity,
				FloatChannelId::Desaturation => overrides.desaturation,
				FloatChannelId::Temperature => overrides.temperature,
				FloatChannelId::Ambient | FloatChannelId::DaylightStrength => overrides.light_strength,
				FloatChannelId::WindIntensity => overrides.wind_intensity,
				_ => overrides.wind_angle_intensity,
			};
			let value = wanted.map_or(natural_value, |o| natural_value + (o.value - natural_value) * o.share);
			equal[slot] += usize::from((f64::from(value) - number(row, key)).abs() < NOISE_TOLERANCE);
		}
	});
	if found.is_none() {
		eprintln!("skipped: no {RUN} golden run");
		return;
	}
	for (slot, (_, key)) in CHANNELS.iter().enumerate() {
		eprintln!("{key}: {} of {hours} running hours equal", equal[slot]);
		assert_eq!(equal[slot], hours, "{key}");
	}
}

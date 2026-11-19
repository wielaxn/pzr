//! The weather generator against the stock's periods: the front strength and the stage list of every real period in the ten worlds of the
//! `w1_year_*` probe runs (spec weather WP2, WP5, WP6; 1,058 periods in the spec's count). The stock's front strength counts days on the host's
//! calendar (the runs were made in US/Eastern): run these tests with `TZ=America/New_York`.

mod support;

use pz_climate::logic::day_calendar::{ClockMoment, DayCalendar};
use pz_climate::logic::noise_offsets::NoiseOffsets;
use pz_climate::weather_period::front_type::FrontType;
use pz_climate::weather_period::period_generation::{
	DaySeason, FrontTick, WorldWeather, period_for_front,
};
use serde_json::Value;

const STRENGTH_TOLERANCE: f64 = 1e-4;
const LENGTH_TOLERANCE_HOURS: f64 = 1e-3;
const MINUTES_PER_HOUR: f64 = 60.0;

fn number(
	row: &Value,
	key: &str,
) -> f64 {
	row[key].as_f64().unwrap_or_else(|| panic!("the row has no {key}"))
}

/// The start events of the real periods: marked as real, or (older runs) the last start before the hour the period is first seen running.
fn real_starts(rows: &[Value]) -> Vec<&Value> {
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

fn world_of(rows: &[Value]) -> WorldWeather {
	let setup = rows.iter().find(|row| row["tag"] == "setup").expect("the setup row");
	let offset = |at: usize| setup["offsets"][at].as_f64().expect("an offset");
	WorldWeather {
		offsets: NoiseOffsets {
			a: offset(0),
			b: offset(1),
			c: offset(2),
			d: offset(3),
		},
		rain_option: number(setup, "rain") as u8,
		calendar: DayCalendar::HostZone,
	}
}

fn tick_of(event: &Value) -> FrontTick {
	let time_of_day = number(event, "tod");
	let hour = time_of_day.floor();
	let minute = ((time_of_day - hour) * MINUTES_PER_HOUR + 1e-6).floor();
	FrontTick {
		age_hours: number(event, "age"),
		moment: ClockMoment {
			year: number(event, "year") as i32,
			month: number(event, "month") as i32,
			day: number(event, "day") as i32 + 1,
			hour: hour as i32,
			minute: minute as i32,
		},
		wind_angle_degrees: number(event, "angle") as f32,
	}
}

struct Counts {
	periods: usize,
	strength_equal: usize,
	list_equal: usize,
}

fn check_run(rows: &[Value]) -> Counts {
	let world = world_of(rows);
	let mut counts = Counts {
		periods: 0,
		strength_equal: 0,
		list_equal: 0,
	};
	for event in real_starts(rows) {
		counts.periods += 1;
		let season = DaySeason {
			id: number(event, "season") as u8,
			mean_temperature: number(event, "mean") as f32,
		};
		let front = FrontType::from_sign(number(event, "front") as i32);
		let Some(period) = period_for_front(front, &world, &tick_of(event), &season) else {
			continue;
		};
		counts.strength_equal += usize::from(
			(f64::from(period.front_strength()) - number(event, "strength")).abs()
				< STRENGTH_TOLERANCE,
		);
		let stock = event["stages"].as_array().expect("the stage list");
		let same = stock.len() == period.stages().len()
			&& stock.iter().zip(period.stages()).all(|(stock_stage, stage)| {
				stock_stage[0].as_i64() == Some(i64::from(stage.kind.id()))
					&& (stock_stage[1].as_f64().unwrap_or(f64::NAN) - stage.length_hours).abs()
						< LENGTH_TOLERANCE_HOURS
			});
		counts.list_equal += usize::from(same);
	}
	counts
}

// ledger: sim.weather.front.001, sim.weather.period.001, sim.climate.weather.001
#[test]
fn every_real_period_of_the_stock_worlds_is_laid_out_the_same() {
	let runs = [
		"w1_year_r3a",
		"w1_year_r3b",
		"w1_year_r3c",
		"w1_year_r3d",
		"w1_year_r3e",
		"w1_year_r3f",
		"w1_year_r1a",
		"w1_year_r2a",
		"w1_year_r4a",
		"w1_year_r5a",
	];
	let (mut periods, mut strengths, mut lists, mut found) = (0, 0, 0, 0);
	for run in runs {
		let Some(rows) = support::golden_rows(run) else {
			eprintln!("skipped: no {run} golden run");
			continue;
		};
		let counts = check_run(&rows);
		eprintln!(
			"{run}: {} periods, strength equal {}, stage list equal {}",
			counts.periods, counts.strength_equal, counts.list_equal
		);
		found += 1;
		periods += counts.periods;
		strengths += counts.strength_equal;
		lists += counts.list_equal;
	}
	if found == 0 {
		return;
	}
	assert_eq!(strengths, periods, "front strengths");
	assert_eq!(lists, periods, "stage lists");
}

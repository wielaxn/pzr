//! The forecast against the stock's (probe `w4_forecast`, spec weather WP14): the 40 day forecasts made at the world's start: which days a
//! period starts on and at which hour, its strength and length, the fog of each day. Run with `TZ=America/New_York`.

mod support;

use pz_climate::forecast::forecaster::{ForecastBasis, Forecaster};
use pz_climate::logic::day_calendar::DayCalendar;
use pz_climate::logic::noise_offsets::NoiseOffsets;
use pz_climate::weather_period::period_generation::WorldWeather;
use pz_core::CalendarDate;
use serde_json::Value;

fn number(
	row: &Value,
	key: &str,
) -> f64 {
	row[key].as_f64().unwrap_or_else(|| panic!("the row has no {key}"))
}

// ledger: sim.weather.forecast.001
#[test]
fn the_forecast_of_a_new_world_equals_the_stocks() {
	let Some(rows) = support::golden_rows("w4_forecast") else {
		eprintln!("skipped: no w4_forecast golden run");
		return;
	};
	let setup = rows.iter().find(|row| row["tag"] == "setup").expect("the setup row");
	let offset = |at: usize| setup["offsets"][at].as_f64().expect("an offset");
	let time_of_day = setup["start"][3].as_f64().expect("the start hour");
	let basis = ForecastBasis {
		world: WorldWeather {
			offsets: NoiseOffsets {
				a: offset(0),
				b: offset(1),
				c: offset(2),
				d: offset(3),
			},
			rain_option: 3,
			calendar: DayCalendar::HostZone,
		},
		temperature_setting: 3,
		today: CalendarDate {
			year: setup["start"][0].as_i64().unwrap() as i32,
			month: setup["start"][1].as_i64().unwrap() as i32,
			day: setup["start"][2].as_i64().unwrap() as i32,
		},
		today_midnight_age: number(setup, "age") - time_of_day,
	};
	let mut forecaster = Forecaster::default();
	let mut events = Vec::new();
	forecaster.build(&basis, &mut events);
	let mut ends_equal = 0;
	let (mut days, mut starts_equal, mut strength_equal, mut stages_equal, mut fog_equal) = (0, 0, 0, 0, 0);
	let mut first_weather = None;
	for row in rows.iter().filter(|row| row["tag"] == "fc") {
		let ours = forecaster.day(number(row, "offset") as i32).expect("a forecast day");
		days += 1;
		let stock_starts = row["starts"].as_bool().unwrap_or(false);
		starts_equal += usize::from(ours.weather_starts == stock_starts);
		if stock_starts {
			let hour_equal = (f64::from(ours.weather_start_hour) - number(row, "t0")).abs() < 1.0;
			let strength = ours.period.as_ref().map_or(-1.0, |period| f64::from(period.front_strength()));
			let length = ours.period.as_ref().map_or(0.0, |period| period.duration_hours());
			strength_equal += usize::from(
				hour_equal && (strength - number(row, "strength")).abs() < 1e-3 && (length - number(row, "dur")).abs() < 1e-2,
			);
			first_weather.get_or_insert(number(row, "offset") as i32);
		}
		let stock_stages: Vec<i64> =
			row["stages"].as_array().map_or_else(Vec::new, |list| list.iter().filter_map(Value::as_i64).collect());
		let our_stages: Vec<i64> = ours.stage_ids.iter().map(|id| i64::from(*id)).collect();
		stages_equal += usize::from(our_stages == stock_stages);
		ends_equal += usize::from((f64::from(ours.weather_end_hour) - number(row, "t1")).abs() < 1e-3);
		fog_equal += usize::from(
			ours.fog.has_fog == row["fog"].as_bool().unwrap_or(false)
				&& (!ours.fog.has_fog
					|| ((f64::from(ours.fog.strength) - number(row, "fogStr")).abs() < 1e-3
						&& (f64::from(ours.fog.duration_hours) - number(row, "fogDur")).abs() < 1e-2)),
		);
	}
	eprintln!(
		"{days} days: starts equal {starts_equal}, strength and length of the starts equal {strength_equal}, stage lists {stages_equal}, fog equal {fog_equal}, end hours {ends_equal}; first weather {:?} (stock {})",
		forecaster.days_till_first_weather(),
		number(setup, "first")
	);
	assert_eq!(days, 40);
	assert_eq!(starts_equal, days);
	assert_eq!(fog_equal, days);
	assert_eq!(stages_equal, days);
	assert_eq!(strength_equal, 8);
	assert_eq!(ends_equal, days);
	assert_eq!(forecaster.days_till_first_weather() as f64, number(setup, "first"));
}

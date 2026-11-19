//! The natural climate against the stock's own samples: 2,059 hourly samples of 86 game days in one world (probe `k7_climate`, spec
//! calendar-climate C2 to C4) and the climate of the stock's four solo starts at `OnGameStart` (live-start LS18).

mod support;

use pz_climate::logic::natural_climate::{
	air_mass, air_mass_temperature, base_temperature, daylight_strength, humidity,
	lagged_temperature, night_strength, wind_intensity,
};
use pz_climate::logic::noise_offsets::NoiseOffsets;
use pz_climate::logic::season_day::SeasonDay;
use serde_json::Value;

const TOLERANCE: f64 = 2e-3;
const RAIN_OPTION: u8 = 3;
const HIGH_NOON: f64 = 12.5;

fn number(
	row: &Value,
	key: &str,
) -> f64 {
	row[key].as_f64().unwrap_or_else(|| panic!("the row has no {key}"))
}

/// The season values the probe read from the season object on the sample's day and the next.
fn recorded_days(row: &Value) -> (SeasonDay, SeasonDay) {
	let day = |mean: &str, share: &str, dawn: &str, dusk: &str| SeasonDay {
		dawn: number(row, dawn),
		dusk: number(row, dusk),
		mean_temperature: number(row, mean),
		day_share: number(row, share),
		high_noon: HIGH_NOON,
	};
	(day("mean", "pct", "dawn", "dusk"), day("nmean", "npct", "ndawn", "ndusk"))
}

fn offsets_of(rows: &[Value]) -> NoiseOffsets {
	let setup = rows.iter().find(|row| row["tag"] == "setup").expect("the setup row");
	let value = |at: usize| setup["offsets"][at].as_f64().expect("an offset");
	NoiseOffsets {
		a: value(0),
		b: value(1),
		c: value(2),
		d: value(3),
	}
}

// ledger: sim.climate.natural.001
#[test]
fn the_natural_channels_equal_the_probes_samples_where_no_weather_falls() {
	let Some(rows) = support::golden_rows("k7_climate") else {
		eprintln!("skipped: no k7_climate golden run");
		return;
	};
	let offsets = offsets_of(&rows);
	let hours: Vec<&Value> = rows.iter().filter(|row| row["tag"] == "h").collect();
	let (mut air, mut air_temperature, mut base, mut night, mut temperature, mut wind) =
		(0, 0, 0, 0, 0, 0);
	for row in &hours {
		let (age, hour) = (number(row, "age"), number(row, "tod"));
		let (today, tomorrow) = recorded_days(row);
		let air_t = air_mass_temperature(&offsets, age, RAIN_OPTION);
		air += i32::from((air_mass(&offsets, age, RAIN_OPTION) - number(row, "air")).abs() < 1e-6);
		air_temperature += i32::from((air_t - number(row, "airT")).abs() < 1e-6);
		let base_value = base_temperature(hour, &today, &tomorrow, air_t);
		base += i32::from((base_value - number(row, "base")).abs() < 1e-4);
		night += i32::from((night_strength(hour, &today) - number(row, "night")).abs() < TOLERANCE);
		temperature += i32::from(
			(lagged_temperature(base_value, hour, &today) - number(row, "temp")).abs() < TOLERANCE,
		);
		let share = (1.0 - hour / 24.0) * today.day_share + hour / 24.0 * tomorrow.day_share;
		wind += i32::from(
			(wind_intensity(&offsets, age, air_t, share) - number(row, "wind")).abs() < TOLERANCE,
		);
	}
	let total = hours.len() as i32;
	assert_eq!(total, 2059);
	// the spec's counts: air mass, air mass temperature, base temperature and night strength 2,059; temperature 1,510; wind 1,815
	assert_eq!((air, air_temperature, base, night), (total, total, total, total));
	assert!(temperature >= 1510, "temperature {temperature}");
	assert!(wind >= 1815, "wind {wind}");
}

#[test]
fn daylight_and_humidity_equal_the_probes_samples_outside_the_weather() {
	let Some(rows) = support::golden_rows("k7_climate") else {
		eprintln!("skipped: no k7_climate golden run");
		return;
	};
	let offsets = offsets_of(&rows);
	let (mut daylight, mut damp, mut total) = (0, 0, 0);
	for row in rows.iter().filter(|row| row["tag"] == "h") {
		total += 1;
		let (age, hour) = (number(row, "age"), number(row, "tod"));
		let (today, tomorrow) = recorded_days(row);
		let share = (1.0 - hour / 24.0) * today.day_share + hour / 24.0 * tomorrow.day_share;
		let night = night_strength(hour, &today);
		daylight += i32::from(
			(daylight_strength(night, share, number(row, "wind")) - number(row, "day")).abs()
				< TOLERANCE,
		);
		let fog = number(row, "fog");
		damp += i32::from(
			(humidity(&offsets, age, RAIN_OPTION, number(row, "temp"), fog) - number(row, "hum"))
				.abs()
				< TOLERANCE,
		);
	}
	assert_eq!(total, 2059);
	assert!(daylight >= 1686, "daylight {daylight}");
	assert!(damp >= 1652, "humidity {damp}");
}

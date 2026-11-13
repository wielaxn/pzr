//! The fitted season values against the probe days (the fit and its hold-out are in `season_fit.rs`): the 86 consecutive days of `k7_climate`
//! (dawn, dusk, mean temperature, day share) and the monthly samples of the `l1_clear` probe (dawn and dusk).

mod support;

use pz_climate::logic::season_fit::season_day;
use pz_climate::logic::temperature_setting::TemperatureRange;
use pz_core::CalendarDate;
use serde_json::Value;

const DAWN_DUSK_TOLERANCE_HOURS: f64 = 0.045;
const MEAN_TOLERANCE_DEGREES: f64 = 0.01;
const DAY_SHARE_TOLERANCE: f64 = 1e-6;

fn date_of(row: &Value) -> CalendarDate {
	CalendarDate {
		year: row["y"].as_i64().expect("the year") as i32,
		month: row["mo"].as_i64().expect("the month") as i32,
		day: row["d"].as_i64().expect("the day") as i32,
	}
}

fn number(
	row: &Value,
	key: &str,
) -> f64 {
	row[key].as_f64().unwrap_or_else(|| panic!("no {key}"))
}

#[test]
fn the_fitted_days_follow_the_86_probe_days() {
	let Some(rows) = support::golden_rows("k7_climate") else {
		eprintln!("skipped: no k7_climate golden run");
		return;
	};
	let range = TemperatureRange::for_setting(3);
	let mut seen = 0;
	for row in rows.iter().filter(|row| row["tag"] == "h") {
		let day = season_day(date_of(row), 0, range);
		assert!((day.dawn - number(row, "dawn")).abs() < DAWN_DUSK_TOLERANCE_HOURS, "dawn {row}");
		assert!((day.dusk - number(row, "dusk")).abs() < DAWN_DUSK_TOLERANCE_HOURS, "dusk {row}");
		assert!(
			(day.mean_temperature - number(row, "mean")).abs() < MEAN_TOLERANCE_DEGREES,
			"mean {row}"
		);
		assert!((day.day_share - number(row, "pct")).abs() < DAY_SHARE_TOLERANCE, "share {row}");
		seen += 1;
	}
	assert_eq!(seen, 2059);
}

#[test]
fn the_fitted_dawn_and_dusk_follow_the_year_of_monthly_samples() {
	let Some(rows) = support::golden_rows("l1_clear") else {
		eprintln!("skipped: no l1_clear golden run");
		return;
	};
	let range = TemperatureRange::for_setting(3);
	let samples: Vec<&Value> = rows.iter().filter(|row| row["dawn"].is_number()).collect();
	assert!(!samples.is_empty());
	for row in samples {
		let day = season_day(date_of(row), 0, range);
		assert!((day.dawn - number(row, "dawn")).abs() < DAWN_DUSK_TOLERANCE_HOURS, "dawn {row}");
		assert!((day.dusk - number(row, "dusk")).abs() < DAWN_DUSK_TOLERANCE_HOURS, "dusk {row}");
	}
}

//! The snow strength and the wet ground against the stock's runs (spec weather WP19 and WP20): `w3_snow_a` (a winter at one-minute steps, one row
//! per game hour with the hour's largest snowfall, melt term and summed rain) and `w5_wet` (admin rain of 0.25, 0.5 and 1, then none).

mod support;

use pz_climate::puddles::puddle_values::{PuddleId, Puddles};
use pz_climate::snow::snow_ground::SnowGround;
use serde_json::Value;

fn number(
	row: &Value,
	key: &str,
) -> f64 {
	row[key].as_f64().unwrap_or_else(|| panic!("the row has no {key}"))
}

// ledger: sim.weather.snow.001
#[test]
fn the_snow_strength_follows_the_hours_snowfall_and_melt() {
	let Some(rows) = support::golden_rows("w3_snow_a") else {
		eprintln!("skipped: no w3_snow_a golden run");
		return;
	};
	let hours: Vec<&Value> = rows.iter().filter(|row| row["tag"] == "h").collect();
	let (mut dry_hours, mut within_two_thousandths, mut within_two_hundredths, mut rainy_hours, mut rainy_not_above) = (0, 0, 0, 0, 0);
	let (mut targets, mut fractions) = (0, 0);
	for pair in hours.windows(2) {
		let (previous, row) = (pair[0], pair[1]);
		let ground = SnowGround::with_strength(number(row, "snowStr") as f32);
		targets += usize::from(i64::from(ground.target()) == row["cellTarget"].as_i64().unwrap_or(-1));
		fractions += usize::from((f64::from(ground.fraction()) - number(row, "snowFrac")).abs() < 1e-4);
		// The probe's one-minute steps drift against the clock's hours, so an hour holds 59 to 62 of them; the rule counts what the row summed.
		if !(59.0..=62.0).contains(&number(row, "ticks")) {
			continue;
		}
		let predicted = SnowGround::strength_after_hour(
			number(previous, "snowStr") as f32,
			number(row, "fall") as f32,
			(number(row, "melt") + number(row, "rain")) as f32,
		);
		let stock = number(row, "snowStr");
		if number(row, "rain") == 0.0 {
			dry_hours += 1;
			within_two_thousandths += usize::from((f64::from(predicted) - stock).abs() < 2e-3);
			within_two_hundredths += usize::from((f64::from(predicted) - stock).abs() < 2e-2);
		} else {
			rainy_hours += 1;
			rainy_not_above += usize::from(stock <= f64::from(predicted) + 1e-3);
		}
	}
	eprintln!(
		"snow: {} hours; hours without rain {dry_hours}: within 2e-3 {within_two_thousandths}, within 0.02 {within_two_hundredths}; rainy hours {rainy_hours}, not above the rule {rainy_not_above}; target equal {targets}, fraction equal {fractions}",
		hours.len()
	);
	assert!(within_two_hundredths * 100 >= dry_hours * 97, "within 0.02: {within_two_hundredths} of {dry_hours}");
	assert_eq!(targets, hours.len() - 1);
}

/// The puddle values of the stock's rows, 20 updates apart: the change over those updates against the rates of the spec, run with the multiplier
/// the row read (it varies by a few per cent from update to update, so the change is compared by its share).
#[test]
fn the_wet_ground_rates_equal_the_stocks() {
	const UPDATES_BETWEEN_ROWS: f64 = 20.0;
	let Some(rows) = support::golden_rows("w5_wet") else {
		eprintln!("skipped: no w5_wet golden run");
		return;
	};
	let samples: Vec<&Value> = rows.iter().filter(|row| row["tag"] == "r").collect();
	let mut worst = 0.0_f64;
	let mut compared = 0;
	for pair in samples.windows(2) {
		let (before, after) = (pair[0], pair[1]);
		if before["phase"] != after["phase"] || number(after, "tick") - number(before, "tick") != UPDATES_BETWEEN_ROWS {
			continue;
		}
		let mut puddles = Puddles::default();
		puddles.float_mut(PuddleId::WetGround).set_internal(number(before, "wet") as f32);
		puddles.float_mut(PuddleId::PuddleSize).set_internal(number(before, "size") as f32);
		puddles.float_mut(PuddleId::MuddyPuddles).set_internal(number(before, "mud") as f32);
		let multiplier = (number(before, "thirty") + number(after, "thirty")) as f32 / 2.0;
		for _ in 0..UPDATES_BETWEEN_ROWS as usize {
			puddles.update(number(after, "rain") as f32, number(after, "temp") as f32, multiplier);
		}
		for (value, key, start) in [
			(puddles.wet_ground(), "wet", number(before, "wet")),
			(puddles.puddle_size(), "size", number(before, "size")),
			(puddles.muddy_puddles(), "mud", number(before, "mud")),
		] {
			let stock_change = number(after, key) - start;
			let our_change = f64::from(value) - start;
			let at_a_limit = number(after, key) >= 1.0 || number(after, key) <= 0.0 || start >= 1.0;
			if stock_change.abs() > 1e-3 && !at_a_limit {
				worst = worst.max(((our_change - stock_change) / stock_change).abs());
				compared += 1;
			}
		}
	}
	eprintln!("wet ground: {compared} changes over 20 updates compared; worst relative error {worst:.4}");
	assert!(compared > 0);
	assert!(worst < 0.06, "worst relative error {worst}");
}

//! `ClimateLight::at_hour` against the hours the light probe held (`spec/render/lighting-sky.md` LS11): the sky light of the clear-day stand-in
//! at each row's hour lies near what the stock's own climate gave then. The rows are 17 hours in one world with its own weather, so the
//! tolerance is the weather's: a few percent of the light.

mod probe_rows;

use probe_rows::probe_rows;
use pz_light::{ClimateLight, SkySettings, sky_light};

/// How far the stand-in's channel may lie from the stock's, in bytes (measured: 3 over the 138 rows; the rows had their own clouds).
const TOLERANCE_BYTES: u8 = 6;

#[test]
fn the_clear_day_stand_in_is_near_the_probes_sky_at_each_hour() {
	let Some(rows) = probe_rows("climate") else {
		eprintln!("skipped: no lgprobe run under .local/motion");
		return;
	};
	let mut worst = 0u8;
	for row in &rows {
		let hour = row["tod"].as_f64().expect("the hour") as f32;
		let ours = sky_light(&ClimateLight::at_hour(hour), &SkySettings::default());
		let packed = row["sky"].as_u64().expect("the sky light integer") as u32;
		let stock = [(packed >> 16) as u8, (packed >> 8) as u8, packed as u8];
		let integer = [ours.blue, ours.green, ours.red];
		for (got, want) in integer.iter().zip(stock) {
			worst = worst.max(got.abs_diff(want));
		}
	}
	eprintln!("worst channel difference over {} rows: {worst} bytes", rows.len());
	assert!(worst <= TOLERANCE_BYTES, "worst difference {worst}");
}

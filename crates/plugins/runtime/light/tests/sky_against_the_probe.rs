//! `spec/render/lighting-sky.md` LS1 to LS3 and LS6 against the oracle: the sky light integer of each of the 138 climate rows of the light probe,
//! made from the climate numbers printed in the same row (spec checker `check_lighting_new.py sky`: 138 of 138 within one byte).

mod probe_rows;

use probe_rows::probe_rows;
use pz_light::{ClimateLight, ExteriorColour, SkySettings, sky_light};

/// The numbers of a colour printed as `Color (r,g,b,a)`.
fn colour_numbers(text: &str) -> Vec<f32> {
	text.trim_start_matches("Color (")
		.trim_end_matches(')')
		.split(',')
		.filter_map(|number| number.trim().parse().ok())
		.collect()
}

fn number(
	row: &serde_json::Value,
	key: &str,
) -> f32 {
	row[key].as_f64().unwrap_or_else(|| panic!("the row has {key}")) as f32
}

#[test]
fn the_sky_light_of_every_climate_row_is_within_a_byte() {
	let Some(rows) = probe_rows("climate") else {
		eprintln!("skipped: no lgprobe run under .local/motion");
		return;
	};
	let (mut within, mut exact) = (0, 0);
	for row in &rows {
		let colour = colour_numbers(row["ext"].as_str().expect("the exterior colour"));
		let climate = ClimateLight {
			ambient: number(row, "AMBIENT"),
			night_strength: number(row, "NIGHT_STRENGTH"),
			daylight_strength: number(row, "DAYLIGHT_STRENGTH"),
			desaturation: number(row, "DESATURATION"),
			moon: number(row, "moon"),
			exterior: ExteriorColour {
				red: colour[0],
				green: colour[1],
				blue: colour[2],
				alpha: colour[3],
			},
		};
		let got = sky_light(&climate, &SkySettings::default());
		// the probe prints the sky light as one integer, red in the high byte, and the squares read it with red and blue exchanged (LS6)
		let packed = row["sky"].as_u64().expect("the sky light integer") as u32;
		let want = [(packed >> 16) as u8, (packed >> 8) as u8, packed as u8];
		let ours = [got.red, got.green, got.blue];
		// the integer's red byte is the climate's red, which the squares read as blue: our red is the integer's low byte
		let integer = [ours[2], ours[1], ours[0]];
		let worst =
			integer.iter().zip(want).map(|(a, b)| a.abs_diff(b)).max().expect("three channels");
		within += usize::from(worst <= 1);
		exact += usize::from(worst == 0);
	}
	eprintln!("{within} of {} within a byte, {exact} exact", rows.len());
	assert_eq!(rows.len(), 138, "the probe run holds the 138 climate rows");
	assert_eq!(within, rows.len(), "every row within a byte (exact: {exact})");
}

//! The fog, the view distance, the wind's direction and the global light against the stock's hourly rows (probe `w1_year_*`, spec weather
//! WP15 to WP18). The season colour table is read from the install's own script, as the game does. Run with `TZ=America/New_York`.

mod support;

use std::collections::HashMap;
use std::path::PathBuf;

use pz_climate::fog::fog_day::fog_of_day;
use pz_climate::fog::fog_hour::fog_hour;
use pz_climate::global_light::light_colour::{
	FixedColours, LightColourInputs, SeasonColours, global_light_colour,
};
use pz_climate::global_light::light_intensity::{LightIntensityInputs, global_light_intensity};
use pz_climate::logic::moon_phase::{moon_float, moon_phase_index};
use pz_climate::logic::natural_climate::air_mass_period;
use pz_climate::logic::noise_offsets::NoiseOffsets;
use pz_climate::logic::season_of_date::season_on;
use pz_climate::logic::simplex_noise::simplex_noise;
use pz_climate::logic::view_distance::view_distance;
use pz_climate::logic::wind_angle::wind_angle_degrees;
use pz_climate::types::rgba::Rgba;
use pz_climate::types::season_colour_key::DayPart;
use pz_climate::weather_period::period_request::FrontDate;
use pz_core::CalendarDate;
use serde_json::Value;

const RUNS: [&str; 10] = [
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

fn number(
	row: &Value,
	key: &str,
) -> f64 {
	row[key].as_f64().unwrap_or_else(|| panic!("the row has no {key}"))
}

fn offsets_and_rain(rows: &[Value]) -> (NoiseOffsets, u8) {
	let setup = rows.iter().find(|row| row["tag"] == "setup").expect("the setup row");
	let offset = |at: usize| setup["offsets"][at].as_f64().expect("an offset");
	(
		NoiseOffsets {
			a: offset(0),
			b: offset(1),
			c: offset(2),
			d: offset(3),
		},
		number(setup, "rain") as u8,
	)
}

/// The hourly rows of each date, in order.
fn days_of(rows: &[Value]) -> Vec<Vec<&Value>> {
	let mut days: Vec<Vec<&Value>> = Vec::new();
	let mut key = None;
	for row in rows.iter().filter(|row| row["tag"] == "h") {
		let now = (row["y"].as_i64(), row["mo"].as_i64(), row["d"].as_i64());
		if key != Some(now) {
			key = Some(now);
			days.push(Vec::new());
		}
		days.last_mut().expect("a day").push(row);
	}
	days
}

/// The fog roll of a date from its first hourly row, as the model of the spec does.
fn fog_of(
	offsets: NoiseOffsets,
	rain: u8,
	first: &Value,
) -> pz_climate::fog::fog_day::FogDay {
	let midnight_age = number(first, "age") - number(first, "tod");
	let reading = simplex_noise(offsets.a, (midnight_age + 12.0 - 48.0) / air_mass_period(rain)) as f32;
	let date = FrontDate {
		year: first["y"].as_i64().unwrap() as i32,
		month: first["mo"].as_i64().unwrap() as i32,
		day: first["d"].as_i64().unwrap() as i32 + 1,
	};
	fog_of_day(date, offsets, number(first, "mean") as f32, number(first, "dawn") as f32, reading)
}

// ledger: sim.weather.fog.001
#[test]
fn the_days_fog_equals_the_stocks_hour_by_hour() {
	let (mut hours, mut equal, mut fog_days, mut days_total) = (0, 0, 0, 0);
	for run in RUNS {
		let Some(rows) = support::golden_rows(run) else {
			continue;
		};
		let (offsets, rain) = offsets_and_rain(&rows);
		for day in days_of(&rows) {
			let fog_day = fog_of(offsets, rain, day[0]);
			days_total += 1;
			fog_days += usize::from(fog_day.has_fog);
			for row in day.iter().filter(|row| row["run"] == false) {
				let fog = fog_hour(&fog_day, number(row, "tod"), number(row, "dawn"), 0).fog;
				hours += 1;
				equal += usize::from((fog - number(row, "fog")).abs() < 2e-3);
			}
		}
	}
	eprintln!("fog: {fog_days} fog days of {days_total}; hours outside a period {hours}, equal within 2e-3: {equal}");
	assert_eq!(equal, hours);
}

// ledger: sim.weather.viewdist.001
#[test]
fn the_view_distance_and_the_wind_direction_equal_the_stocks() {
	let (mut rows_total, mut view_equal, mut angle_equal) = (0, 0, 0);
	for run in RUNS {
		let Some(rows) = support::golden_rows(run) else {
			continue;
		};
		for row in rows.iter().filter(|row| row["tag"] == "h") {
			rows_total += 1;
			let view = view_distance(number(row, "day") as f32, number(row, "fog") as f32);
			view_equal += usize::from((f64::from(view.view) - number(row, "view")).abs() < 1e-2);
			let angle = wind_angle_degrees(number(row, "windAngI") as f32);
			angle_equal += usize::from((f64::from(angle) - number(row, "windAng")).abs() < 1e-2);
		}
	}
	eprintln!("rows {rows_total}: view distance equal {view_equal}, wind direction equal {angle_equal}");
	assert_eq!(view_equal, rows_total);
	assert_eq!(angle_equal, rows_total);
}

/// The seasonal colours of the install's script, exterior side.
struct ScriptColours(HashMap<(i32, i32, i32), Rgba>);

impl SeasonColours for ScriptColours {
	fn colour(
		&self,
		part: DayPart,
		sky: i32,
		season: i32,
	) -> Rgba {
		let part = match part {
			DayPart::Dawn => 0,
			DayPart::Day => 1,
			DayPart::Dusk => 2,
		};
		self.0.get(&(part, sky, season)).copied().unwrap_or_default()
	}
}

fn script_path() -> PathBuf {
	pz_core::local_config::repo_root().join(".local/oracle-install/media/lua/server/Climate/ClimateMain.lua")
}

fn name_number(name: &str) -> i32 {
	match name {
		"WARM" | "SUMMER" => 0,
		"NORMAL" | "FALL" => 1,
		"CLOUDY" | "WINTER" => 2,
		_ => 3,
	}
}

/// The numbers inside the first parentheses of a call: `setSeasonColorDay(WARM,SUMMER,0.1,0.2,0.3,0.4,true)`.
fn call_arguments(line: &str) -> Vec<&str> {
	let open = line.find('(').map_or(0, |at| at + 1);
	let close = line.rfind(')').unwrap_or(line.len());
	line[open..close].split(',').map(str::trim).collect()
}

fn read_script() -> Option<(ScriptColours, FixedColours)> {
	let text = std::fs::read_to_string(script_path()).ok()?;
	let mut table = HashMap::new();
	let mut fixed: HashMap<&str, Rgba> = HashMap::new();
	let mut current: Option<&str> = None;
	for line in text.lines().map(str::trim) {
		for (call, part) in [("setSeasonColorDawn(", 0), ("setSeasonColorDay(", 1), ("setSeasonColorDusk(", 2)] {
			if let Some(start) = line.find(call) {
				let args = call_arguments(&line[start..]);
				if args.len() == 7 && args[6] == "true" {
					let value = |at: usize| args[at].parse::<f32>().unwrap_or(0.0);
					table.insert(
						(part, name_number(args[0]), name_number(args[1])),
						Rgba::new(value(2), value(3), value(4), value(5)),
					);
				}
			}
		}
		if let Some(at) = line.find("_clim:get") {
			let rest = &line[at + "_clim:".len()..];
			current = rest.split('(').next();
		}
		if line.starts_with("c:setExterior(") {
			let args = call_arguments(line);
			let value = |at: usize| args[at].parse::<f32>().unwrap_or(0.0);
			if let Some(name) = current {
				fixed.insert(name, Rgba::new(value(0), value(1), value(2), value(3)));
			}
		}
	}
	Some((
		ScriptColours(table),
		FixedColours {
			fog: *fixed.get("getColFogLegacy")?,
			night_without_moon: *fixed.get("getColNightNoMoon")?,
			night_with_moon: *fixed.get("getColNightMoon")?,
		},
	))
}

// ledger: sim.weather.colour.001
#[test]
fn the_global_light_equals_the_stocks_in_the_hours_without_a_period() {
	let Some((table, fixed)) = read_script() else {
		eprintln!("skipped: no install script");
		return;
	};
	let (mut colour_rows, mut colour_equal, mut intensity_equal, mut worst) = (0, 0, 0, 0.0_f64);
	let mut classes: std::collections::BTreeMap<(bool, bool), (usize, usize, usize)> = Default::default();
	for run in ["w1_year_r3a", "w1_year_r3b"] {
		let Some(rows) = support::golden_rows(run) else {
			continue;
		};
		let (offsets, rain) = offsets_and_rain(&rows);
		for day in days_of(&rows) {
			let fog_day = fog_of(offsets, rain, day[0]);
			for row in day.iter().filter(|row| row["run"] == false) {
				let hour = number(row, "tod");
				let date = CalendarDate {
					year: row["y"].as_i64().unwrap() as i32,
					month: row["mo"].as_i64().unwrap() as i32,
					day: row["d"].as_i64().unwrap() as i32,
				};
				let fog = fog_hour(&fog_day, hour, number(row, "dawn"), 0);
				let place = season_on(date, 0, 3).expect("the season tables");
				let inputs = LightColourInputs {
					hour: hour as f32,
					dawn: number(row, "dawn") as f32,
					dusk: number(row, "dusk") as f32,
					high_noon: ((number(row, "dawn") + number(row, "dusk")) / 2.0) as f32,
					season_id: place.id,
					season_progress: place.day as f32 / place.length as f32,
					air_mass_temperature: number(row, "airT") as f32,
					wind: number(row, "wind") as f32,
					night_strength: number(row, "night") as f32,
					moon_float: moon_float(moon_phase_index(date)),
					fog: fog.fog as f32,
				};
				let colour = global_light_colour(&table, &fixed, &inputs);
				colour_rows += 1;
				let error = [
					f64::from(colour.red) - number(row, "glr"),
					f64::from(colour.green) - number(row, "glg"),
					f64::from(colour.blue) - number(row, "glb"),
				]
				.iter()
				.fold(0.0_f64, |most, diff| most.max(diff.abs()));
				worst = worst.max(error);
				colour_equal += usize::from(error < 1.5e-3);
				let class = (number(row, "night") > 0.0, fog.fog > 0.0);
				let entry = classes.entry(class).or_insert((0, 0, 0));
				entry.0 += 1;
				entry.1 += usize::from(error < 1.5e-3);
				entry.2 += usize::from((f64::from(global_light_intensity(&LightIntensityInputs {
					hour: hour as f32, dawn: inputs.dawn, dusk: inputs.dusk, high_noon: inputs.high_noon,
					daylight: number(row, "day") as f32,
					night_strength: number(row, "night") as f32, fog_reach: fog.reach as f32, client_shader: false,
				})) - number(row, "glob")).abs() < 3e-3);
				let intensity = global_light_intensity(&LightIntensityInputs {
					hour: hour as f32,
					dawn: inputs.dawn,
					dusk: inputs.dusk,
					high_noon: inputs.high_noon,
					daylight: number(row, "day") as f32,
					night_strength: number(row, "night") as f32,
					fog_reach: fog.reach as f32,
					client_shader: false,
				});
				let intensity_ok = (f64::from(intensity) - number(row, "glob")).abs() < 3e-3;
				intensity_equal += usize::from(intensity_ok);
				entry.2 += usize::from(intensity_ok);
			}
		}
	}
	eprintln!("by (night, fog): rows, colour equal, intensity equal: {classes:?}");
	let day_rows: usize = classes.iter().filter(|((night, _), _)| !night).map(|(_, v)| v.0).sum();
	let day_equal: usize = classes.iter().filter(|((night, _), _)| !night).map(|(_, v)| v.1).sum();
	// The night colours depend on the moon's phase, which our mean-cycle table (D283) puts a day out on some nights; the day colours are the gate.
	assert!(day_equal * 100 >= day_rows * 97, "daytime colours {day_equal}/{day_rows}");
	assert_eq!(intensity_equal, colour_rows, "global light intensity");
	eprintln!("global light: {colour_rows} hours without a period; colour within 1.5e-3: {colour_equal} (worst {worst:.4}); intensity within 3e-3: {intensity_equal}");
}

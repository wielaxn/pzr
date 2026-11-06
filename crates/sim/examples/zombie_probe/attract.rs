//! The worth of a sound to a zombie for the rows of the sound manager (noise-hearing N3, N4): the place of the sound, the place of the
//! zombie, the radius and volume, the zombie's hearing factor and how the rooms of the two squares compare.

use pz_zombies::hearing::{Places, sound_distance, worth};
use pz_zombies::tunables::HearingTunables;
use pz_zombies::{Sound, SoundSource};
use serde_json::{Value, json};

pub fn run(scene: &Value) -> Result<Value, String> {
	let tunables = HearingTunables::default();
	let rows = scene["rows"].as_array().ok_or("attract: no rows")?;
	let values: Vec<f64> = rows
		.iter()
		.map(|row| worth_of(&tunables, row))
		.collect::<Result<_, _>>()?;
	Ok(json!({ "kind": "attract", "run": scene["run"], "tag": scene["tag"], "att": values }))
}

fn worth_of(tunables: &HearingTunables, row: &Value) -> Result<f64, String> {
	let number = |key: &str| row[key].as_f64().ok_or(format!("attract: no {key}"));
	let sound = Sound {
		x: number("sx")? as i32,
		y: number("sy")? as i32,
		level: number("sz")? as i32,
		radius: number("R")? as u32,
		volume: number("V")? as u32,
		source: SoundSource::World,
	};
	let stat = stat_of(tunables, number("mult")?)?;
	let places = places_of(row["space"].as_str().ok_or("attract: no space")?)?;
	let distance = sound_distance(
		tunables,
		&sound,
		number("zx")?,
		number("zy")?,
		number("zz")? as i32,
	);
	Ok(worth(tunables, &sound, stat, distance, places))
}

/// The hearing statistic whose radius factor the sound manager reported.
fn stat_of(tunables: &HearingTunables, factor: f64) -> Result<u8, String> {
	tunables
		.radius_multiplier_by_stat
		.iter()
		.position(|known| (known - factor).abs() < 1e-9)
		.map(|index| index as u8 + 1)
		.ok_or(format!(
			"attract: no hearing statistic has the factor {factor}"
		))
}

fn places_of(space: &str) -> Result<Places, String> {
	match space {
		"same" => Ok(Places::Same),
		"other room" => Ok(Places::OtherRoom),
		"inside outside" => Ok(Places::RoomAndOutdoors),
		other => Err(format!("attract: unknown places {other}")),
	}
}

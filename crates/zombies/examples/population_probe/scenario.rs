//! The scenario lines the probe replays.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

/// A chunk by its numbers.
pub type Chunk = (i32, i32);

/// One population run to replay.
pub struct Scenario {
	pub label: String,
	/// Sandbox option name to value.
	pub options: BTreeMap<String, f64>,
	/// The `ZombieVoronoiNoise` option.
	pub voronoi_noise: bool,
	pub steps: Vec<Step>,
}

/// One step of a run.
pub enum Step {
	Census(CensusStep),
	/// Remove every zombie.
	Clear,
	/// Hurt every `modulus`-th zombie from `hurt_remainder` to health 0.1 and move every one from `shift_remainder` by `shift_x` east.
	Modify {
		modulus: usize,
		hurt_remainder: usize,
		shift_remainder: usize,
		shift_x: f64,
	},
	/// The player moves to a place where nobody lists a census: the population is updated with these loaded chunks at this age.
	Load {
		loaded: BTreeSet<Chunk>,
		age: f64,
	},
	/// A console command at a world age.
	Console {
		command: String,
		age: f64,
	},
	/// `createHordeFromTo` at a world age.
	Horde {
		count: u32,
		from: (f64, f64),
		to: (f64, f64),
		age: f64,
	},
}

/// A census: the world age, the loaded chunks, the chunks the census lists, and the player.
pub struct CensusStep {
	pub tag: String,
	pub set: String,
	pub age: f64,
	pub loaded: BTreeSet<Chunk>,
	pub listed: Vec<Chunk>,
	pub player: (f64, f64),
	/// The oracle's zombies of this census: (x, y, sitting, in a room). Only the ground check reads them.
	pub golden: Vec<(f64, f64, bool, bool)>,
}

impl Scenario {
	/// Reads a scenario line.
	pub fn read(line: &Value) -> Result<Scenario, String> {
		let label = text(line, "label")?.to_owned();
		let options = line["options"]
			.as_object()
			.into_iter()
			.flatten()
			.filter_map(|(name, value)| Some((name.clone(), value.as_f64()?)))
			.collect();
		let steps = line["steps"]
			.as_array()
			.ok_or("a scenario without steps")?
			.iter()
			.map(read_step)
			.collect::<Result<_, _>>()
			.map_err(|e| format!("{label}: {e}"))?;
		Ok(Scenario {
			label,
			options,
			voronoi_noise: line["voronoi"].as_bool().unwrap_or(true),
			steps,
		})
	}
}

fn read_step(step: &Value) -> Result<Step, String> {
	match text(step, "op")? {
		"census" => Ok(Step::Census(CensusStep {
			tag: text(step, "tag")?.to_owned(),
			set: text(step, "set")?.to_owned(),
			age: number(step, "age")?,
			loaded: chunks(&step["loaded"])?.into_iter().collect(),
			listed: chunks(&step["listed"])?,
			player: pair(&step["player"])?,
			golden: golden_zombies(&step["golden"]),
		})),
		"clear" => Ok(Step::Clear),
		"load" => Ok(Step::Load {
			loaded: chunks(&step["loaded"])?.into_iter().collect(),
			age: number(step, "age")?,
		}),
		"modify" => Ok(Step::Modify {
			modulus: number(step, "modulus")? as usize,
			hurt_remainder: number(step, "hurt_remainder")? as usize,
			shift_remainder: number(step, "shift_remainder")? as usize,
			shift_x: number(step, "shift_x")?,
		}),
		"console" => Ok(Step::Console {
			command: text(step, "command")?.to_owned(),
			age: number(step, "age")?,
		}),
		"horde" => Ok(Step::Horde {
			count: number(step, "count")? as u32,
			from: pair(&step["from"])?,
			to: pair(&step["to"])?,
			age: number(step, "age")?,
		}),
		other => Err(format!("unknown step {other}")),
	}
}

fn text<'a>(value: &'a Value, key: &str) -> Result<&'a str, String> {
	value[key].as_str().ok_or_else(|| format!("no text {key}"))
}

fn number(value: &Value, key: &str) -> Result<f64, String> {
	value[key]
		.as_f64()
		.ok_or_else(|| format!("no number {key}"))
}

fn pair(value: &Value) -> Result<(f64, f64), String> {
	let items = value.as_array().ok_or("not a pair")?;
	match items.as_slice() {
		[x, y] => Ok((
			x.as_f64().ok_or("not a number")?,
			y.as_f64().ok_or("not a number")?,
		)),
		_ => Err("not a pair".to_owned()),
	}
}

fn chunks(value: &Value) -> Result<Vec<Chunk>, String> {
	value
		.as_array()
		.ok_or("not a list of chunks")?
		.iter()
		.map(|item| pair(item).map(|(x, y)| (x as i32, y as i32)))
		.collect()
}

fn golden_zombies(value: &Value) -> Vec<(f64, f64, bool, bool)> {
	value
		.as_array()
		.into_iter()
		.flatten()
		.filter_map(|row| {
			let row = row.as_array()?;
			Some((
				row.first()?.as_f64()?,
				row.get(1)?.as_f64()?,
				row.get(2)?.as_bool()?,
				row.get(3)?.as_bool()?,
			))
		})
		.collect()
}

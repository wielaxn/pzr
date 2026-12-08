//! Reading a scenario line (`pzr-sim-scenario/1`, spec/sim/scenario-format.md).

use std::collections::HashMap;

use serde_json::Value as Json;

use crate::scenario::value::{Tolerance, Value, literal};

/// An argument of a call.
#[derive(Debug, Clone)]
pub enum Arg {
	Literal(Value),
	/// `{"ref": name}`: a saved object.
	Reference(String),
	/// `{"enum": "Class.MEMBER"}`.
	Enum(String),
}

/// One step.
#[derive(Debug, Clone)]
pub enum Step {
	Call {
		on: Option<String>,
		function: String,
		args: Vec<Arg>,
		save_as: Option<String>,
		read: bool,
	},
	SetClock {
		nights: i32,
		hour: f64,
	},
	SetMultiplier {
		raw: f64,
	},
	Repeat {
		times: usize,
		steps: Vec<Step>,
	},
	/// Gives the player the experience boosts of a profession (by identifier, from the recorded script dump).
	Profession {
		id: String,
	},
}

/// One scenario.
#[derive(Debug, Clone)]
pub struct Scenario {
	pub id: String,
	/// The line's `setup` object, read by [`crate::scenario::setup`].
	pub setup: Json,
	pub steps: Vec<Step>,
	/// The line's `desc` object: the inputs the case's checker model was written from (movement and combat cases).
	pub desc: Json,
	/// Absolute tolerance for every number read (`tol`); zero means none.
	pub tolerance: f64,
	/// Relative tolerance per read index (`rtol`).
	pub relative_tolerance: HashMap<usize, f64>,
}

impl Scenario {
	/// How the number at read `index` is compared.
	pub fn tolerance_of_read(&self, index: usize) -> Tolerance {
		if let Some(&share) = self.relative_tolerance.get(&index) {
			Tolerance::Relative(share)
		} else if self.tolerance > 0.0 {
			Tolerance::Absolute(self.tolerance)
		} else {
			Tolerance::Float32
		}
	}
}

/// The clock a case starts at when it names none (spec scenario-format: nights 0, hour 9).
pub const DEFAULT_HOUR: f64 = 9.0;

pub fn parse_scenario(line: &str) -> Result<Scenario, String> {
	let json: Json = serde_json::from_str(line).map_err(|e| e.to_string())?;
	let id = json["id"].as_str().ok_or("scenario without id")?.to_owned();
	let steps = parse_steps(&json["steps"]).map_err(|e| format!("{id}: {e}"))?;
	Ok(Scenario {
		id,
		setup: json["setup"].clone(),
		steps,
		desc: json["desc"].clone(),
		tolerance: json["tol"].as_f64().unwrap_or(0.0),
		relative_tolerance: relative_tolerances(&json["rtol"]),
	})
}

fn relative_tolerances(json: &Json) -> HashMap<usize, f64> {
	json.as_object()
		.map(|map| {
			map.iter()
				.filter_map(|(index, tol)| Some((index.parse().ok()?, tol.as_f64()?)))
				.collect()
		})
		.unwrap_or_default()
}

fn parse_steps(json: &Json) -> Result<Vec<Step>, String> {
	json.as_array()
		.ok_or("steps is not a list")?
		.iter()
		.map(parse_step)
		.collect()
}

fn parse_step(json: &Json) -> Result<Step, String> {
	match json["op"].as_str() {
		Some("call") => parse_call(json),
		Some("set_clock") => Ok(Step::SetClock {
			nights: json["time"]["nights"].as_i64().unwrap_or(0) as i32,
			hour: json["time"]["hour"].as_f64().unwrap_or(DEFAULT_HOUR),
		}),
		Some("set_multiplier") => Ok(Step::SetMultiplier {
			raw: json["m"].as_f64().ok_or("set_multiplier without m")?,
		}),
		Some("repeat") => Ok(Step::Repeat {
			times: json["n"].as_u64().ok_or("repeat without n")? as usize,
			steps: parse_steps(&json["steps"])?,
		}),
		Some("profession") => Ok(Step::Profession {
			id: json["id"]
				.as_str()
				.ok_or("profession without an id")?
				.to_owned(),
		}),
		other => Err(format!("unknown step op {other:?}")),
	}
}

fn parse_call(json: &Json) -> Result<Step, String> {
	let args = match json["args"].as_array() {
		Some(list) => list.iter().map(parse_arg).collect::<Result<_, _>>()?,
		None => Vec::new(),
	};
	Ok(Step::Call {
		on: json["on"].as_str().map(str::to_owned),
		function: json["fn"].as_str().ok_or("call without fn")?.to_owned(),
		args,
		save_as: json["as"].as_str().map(str::to_owned),
		read: json["read"].as_bool().unwrap_or(false),
	})
}

fn parse_arg(json: &Json) -> Result<Arg, String> {
	if let Some(name) = json["ref"].as_str() {
		return Ok(Arg::Reference(name.to_owned()));
	}
	if let Some(member) = json["enum"].as_str() {
		return Ok(Arg::Enum(member.to_owned()));
	}
	if json["null"].as_bool() == Some(true) {
		return Ok(Arg::Literal(Value::Nil));
	}
	literal(json).map(Arg::Literal)
}

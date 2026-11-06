//! Reading a scenario line (`pzr-sim-scenario/1`, spec/sim/scenario-format.md).

use serde_json::Value as Json;

use crate::value::{Value, literal};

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
	/// The raw update multiplier: no item rule reads it.
	SetMultiplier,
	Repeat {
		times: usize,
		steps: Vec<Step>,
	},
}

/// The settings a case starts with.
#[derive(Debug, Clone, Default)]
pub struct Setup {
	pub nights: i32,
	pub hour: f64,
	pub food_rot_speed: Option<i32>,
	pub fridge_factor: Option<i32>,
	pub electricity_shut_days: Option<i32>,
}

/// One scenario.
#[derive(Debug, Clone)]
pub struct Scenario {
	pub id: String,
	pub setup: Setup,
	pub steps: Vec<Step>,
}

/// The clock a case starts at when it names none (spec/sim/scenario-format.md: nights 0, hour 9).
const DEFAULT_HOUR: f64 = 9.0;

pub fn parse_scenario(line: &str) -> Result<Scenario, String> {
	let json: Json = serde_json::from_str(line).map_err(|e| e.to_string())?;
	let id = json["id"].as_str().ok_or("scenario without id")?.to_owned();
	let steps = parse_steps(&json["steps"]).map_err(|e| format!("{id}: {e}"))?;
	Ok(Scenario {
		id,
		setup: parse_setup(&json["setup"]),
		steps,
	})
}

fn parse_setup(json: &Json) -> Setup {
	let sandbox = |name: &str| json["sandbox"][name].as_i64().map(|n| n as i32);
	Setup {
		nights: json["time"]["nights"].as_i64().unwrap_or(0) as i32,
		hour: json["time"]["hour"].as_f64().unwrap_or(DEFAULT_HOUR),
		food_rot_speed: sandbox("FoodRotSpeed"),
		fridge_factor: sandbox("FridgeFactor"),
		electricity_shut_days: sandbox("ElecShutModifier"),
	}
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
		Some("set_multiplier") => Ok(Step::SetMultiplier),
		Some("repeat") => Ok(Step::Repeat {
			times: json["n"].as_u64().ok_or("repeat without n")? as usize,
			steps: parse_steps(&json["steps"])?,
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

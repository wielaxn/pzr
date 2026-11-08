//! What the two probes of `pz-nav` share: a `path` step of a navigation case line turned into a request, and an answer written as
//! a row of the oracle's golden format (`tests/oracle/sim/check_paths.py` reads both).

use pz_nav::{Actor, PathRequest, PathStatus, Route};
use pz_probe_kit::ordered::Json;
use pz_world::view::SquarePos;
use serde_json::Value;

/// Digits after the point in lengths and positions (the oracle reports three).
const THOUSANDTHS: f64 = 1000.0;

pub fn request_of(
	step: &Value,
	origin: (i32, i32),
) -> Result<PathRequest, String> {
	let square = |key: &str, level_key: &str| -> Result<SquarePos, String> {
		let at = step[key].as_array().ok_or(format!("step without {key}"))?;
		let coordinate = |i: usize| at[i].as_i64().map(|n| n as i32).ok_or("bad coordinate");
		let level = step.get(level_key).and_then(Value::as_i64).unwrap_or(0) as i32;
		Ok(SquarePos::new(coordinate(0)? - origin.0, coordinate(1)? - origin.1, level))
	};
	let actor = match step["actor"].as_str() {
		Some("player") => Actor::Player,
		_ => Actor::Zombie,
	};
	Ok(PathRequest {
		actor,
		start: square("from", "level")?,
		goal: square("to", "to_level")?,
	})
}

/// One answer as a row; `ticks` is the number of updates between the request and its answer.
pub fn row(
	case: &Value,
	number: usize,
	step: &Value,
	actor: Actor,
	status: PathStatus,
	ticks: u64,
	route: &Route,
) -> String {
	let result = match status {
		PathStatus::Found => "HasPath",
		PathStatus::Failed => "Failed",
		PathStatus::Arrived => "Succeeded",
	};
	let (from, to) = (&step["from"], &step["to"]);
	let nodes = route.points.iter().map(|point| {
		Json::array([
			Json::Float(thousandths(f64::from(point.x))),
			Json::Float(thousandths(f64::from(point.y))),
			Json::Int(i64::from(point.level)),
			Json::Int(i64::from(point.flags.0)),
		])
	});
	Json::object([
		("kind", Json::text("query")),
		("id", Json::text(case["id"].as_str().unwrap_or_default())),
		("qi", Json::Int(number as i64)),
		("sx", Json::Int(from[0].as_i64().unwrap_or_default())),
		("sy", Json::Int(from[1].as_i64().unwrap_or_default())),
		("tx", Json::Int(to[0].as_i64().unwrap_or_default())),
		("ty", Json::Int(to[1].as_i64().unwrap_or_default())),
		(
			"actor",
			Json::text(if actor == Actor::Player {
				"player"
			} else {
				"zombie"
			}),
		),
		("result", Json::text(result)),
		("ticks", Json::Int(ticks as i64)),
		("len", Json::Float(thousandths(route.length))),
		("nodes", Json::array(nodes)),
	])
	.line()
}

pub fn thousandths(value: f64) -> f64 {
	(value * THOUSANDTHS).round() / THOUSANDTHS
}

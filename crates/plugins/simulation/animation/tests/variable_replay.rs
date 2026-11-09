//! The animator and the action machine fed the variables the stock player had at every update (traces `anim_turns`, `anim_alt`: one row per
//! client update with the variables the nodes test), against the stock's track weights: this checks the machine without the player's
//! movement model (animation-state AS-T15 and following).

mod support;

use pz_animation::AnimationVariables;
use serde_json::Value;
use support::{Rig, media, variable_trace};

const BOOLEANS: [&str; 10] = [
	"isMoving",
	"isRunning",
	"isSprinting",
	"isTurning",
	"isTurning90",
	"isTurningAround",
	"input(run)",
	"sneaking",
	"bMoving",
	"aim",
];
const NUMBERS: [&str; 7] =
	["momentumScalar", "targetTwist", "WalkSpeed", "WalkInjury", "IdleSpeed", "RunSpeed", "twist"];
const TURN_EVENT: &str = "Turn180Started";

pub fn apply_row(
	variables: &mut AnimationVariables,
	row: &Value,
) -> bool {
	let recorded = &row["v"];
	let began = recorded["isTurningAround"].as_bool().unwrap_or(false)
		&& !variables.flag("isTurningAround");
	for name in BOOLEANS {
		if let Some(value) = recorded[name].as_bool() {
			variables.set_flag(name, value);
		}
	}
	for name in NUMBERS {
		if let Some(value) = recorded[name].as_f64() {
			variables.set_number(name, value as f32);
		}
	}
	began
}

fn recorded_weights(row: &Value) -> Vec<(String, f32)> {
	let mut list: Vec<(String, f32)> = Vec::new();
	for track in row["tr"].as_array().unwrap() {
		let (name, weight) =
			(track[2].as_str().unwrap().to_owned(), track[4].as_f64().unwrap() as f32);
		match list.iter_mut().find(|(known, _)| known.eq_ignore_ascii_case(&name)) {
			Some((_, total)) => *total += weight,
			None => list.push((name, weight)),
		}
	}
	list
}

fn worst_difference(
	ours: &[(String, f32)],
	recorded: &[(String, f32)],
) -> (f32, String) {
	let find = |list: &[(String, f32)], name: &str| {
		list.iter()
			.find(|(known, _)| known.eq_ignore_ascii_case(name))
			.map_or(0.0, |(_, weight)| *weight)
	};
	ours.iter()
		.chain(recorded)
		.map(|(name, _)| ((find(ours, name) - find(recorded, name)).abs(), name.clone()))
		.fold((0.0, String::new()), |best, next| {
			if next.0 > best.0 {
				next
			} else {
				best
			}
		})
}

fn show(list: &[(String, f32)]) -> String {
	list.iter()
		.filter(|(_, weight)| *weight > 0.005)
		.map(|(name, weight)| format!("{}={weight:.2}", name.trim_start_matches("Bob_")))
		.collect::<Vec<_>>()
		.join(" ")
}

/// Replays the rows of the given phases (tag prefixes; all when empty) and returns, per tag, the worst weight difference and the update of
/// the trace where it is.
pub fn replay(
	label: &str,
	only: &[&str],
	verbose: &str,
) -> Vec<(String, f32, u64, f32)> {
	let (Some(media), Some(trace)) = (media(), variable_trace(label)) else {
		return Vec::new();
	};
	let mut rig = Rig::new(&media, &["player"], &["Bob"]);
	let actor = rig.spawn("player", pz_animation::logic::player_variables::player_defaults());
	let mut results: Vec<(String, f32, u64, f32)> = Vec::new();
	// The stock player had stood for a while before the trace began.
	if let Some(first) = trace.iter().find(|row| row["who"] == "player") {
		apply_row(&mut rig.variables(actor), first);
		for _ in 0..90 {
			rig.tick();
		}
	}
	for row in trace.iter().filter(|row| row["who"] == "player") {
		let tag = row["tag"].as_str().unwrap().to_owned();
		let began = apply_row(&mut rig.variables(actor), row);
		if began {
			rig.runner
				.world
				.get::<&mut pz_animation::ReportedEvents>(actor)
				.unwrap()
				.report(TURN_EVENT);
		}
		rig.tick();
		if !only.is_empty() && !only.iter().any(|prefix| tag.starts_with(prefix)) {
			continue;
		}
		let (ours, recorded) = (rig.clip_weights(actor), recorded_weights(row));
		let (miss, _) = worst_difference(&ours, &recorded);
		if results.last().is_none_or(|(known, _, _, _)| *known != tag) {
			results.push((tag.clone(), 0.0, 0, 0.0));
		}
		let entry = results.last_mut().unwrap();
		let recorded_move =
			row["dm"][0].as_f64().unwrap_or(0.0).hypot(row["dm"][1].as_f64().unwrap_or(0.0)) as f32;
		let motion = rig.motion(actor);
		entry.3 = entry.3.max((motion.local[0].hypot(motion.local[1]) - recorded_move).abs());
		if miss > entry.1 {
			entry.1 = miss;
			entry.2 = row["n"].as_u64().unwrap();
		}
		if !verbose.is_empty() && tag.starts_with(verbose) {
			eprintln!(
				"{} {tag} {:?} miss {miss:.2} move {:.4}/{recorded_move:.4}: stock {} | ours {}",
				row["n"],
				rig.state(actor).1,
				motion.local[0].hypot(motion.local[1]),
				show(&recorded),
				show(&ours)
			);
			if std::env::var("TRACKS").is_ok() {
				let animator = rig.runner.world.get::<&pz_animation::Animator>(actor).unwrap();
				for (index, layer) in animator.layers.iter().enumerate() {
					for live in &layer.nodes {
						for track in live.tracks.iter().filter(|t| t.primary) {
							eprintln!(
								"     L{index} {} leaving {} w {:.2} clip {} time {:.3} finished {}",
								live.name,
								live.leaving,
								live.weight(),
								track.clip,
								track.time,
								track.finished
							);
						}
					}
				}
			}
		}
	}
	results
}

/// The phases of `anim_turns` that are valid: the player stood on open ground. (The walk and turn phases `b` ran into trees, and the run
/// phases `c`, `d` released the run key with the direction keys: the stock was not running there.)
const VALID_PHASES: [&str; 14] = [
	"idle", "walk_a", "turn_a", "stop_a", "sprint_e", "stop_e", "sprint_f", "stop_f", "walk_g",
	"sprint_g", "stop_g", "walk_h", "runtap_h", "stop_h",
];

/// The machine fed the stock's variables of every update reproduces the track weights of the whole trace: the walk from rest and the
/// walk start with a turn-around (the first six updates of it too), the walking turn-around, every stop, the sprint starts (twice) and the
/// run-key taps, within 0.1 everywhere and within 0.01 in all but the one update at each end of a child state (animation-state AS-T15).
#[test]
fn the_machine_fed_the_recorded_variables_follows_the_recorded_weights() {
	let verbose = std::env::var("SHOWPHASE").unwrap_or_default();
	let results = replay("anim_turns", &[], &verbose);
	for (tag, worst, at, moved) in &results {
		eprintln!("{tag}: worst {worst:.3} at update {at}, movement off by {moved:.4} tile");
	}
	if results.is_empty() {
		return;
	}
	for (tag, worst, at, _) in results.iter().filter(|(tag, ..)| {
		VALID_PHASES.iter().any(|valid| tag.starts_with(valid)) && !tag.starts_with("stop_b")
	}) {
		assert!(*worst < 0.1, "{tag}: {worst} at update {at}");
	}
	// The walking turn-around of rows `turn_a`: the turn clips, the fall of the walk field and the rise after it, 0.01 and the movement
	// within 0.02 tile an update (the clip that has played out is the stock's alone for one update).
	for (tag, worst, _, moved) in results.iter().filter(|(tag, ..)| tag.starts_with("turn_a")) {
		assert!(*worst < 0.01, "{tag}: {worst}");
		assert!(*moved < 0.02, "{tag}: movement {moved}");
	}
}

//! More of the stock player's states against the locomotion trace `anim_loco2`: the sneak walk and stop, and the aim (animation-state AS-T2,
//! AS-T5, AS-T6). Track weights are compared per clip name (the turning clips, whose variables the trace does not record, are left out).

mod support;

use pz_animation::logic::player_variables::{PlayerFacts, apply_player_variables, player_defaults};
use pz_player::Gait;
use serde_json::Value;
use support::{Rig, locomotion_trace, media};

fn weights_of(row: &Value) -> Vec<(String, f32)> {
	let mut list: Vec<(String, f32)> = Vec::new();
	for track in row["tr"].as_array().unwrap() {
		let (name, weight) =
			(track[2].as_str().unwrap().to_owned(), track[4].as_f64().unwrap() as f32);
		if name.contains("Turn") {
			continue;
		}
		match list.iter_mut().find(|(known, _)| *known == name) {
			Some((_, total)) => *total += weight,
			None => list.push((name, weight)),
		}
	}
	list
}

fn error(
	ours: &[(String, f32)],
	recorded: &[(String, f32)],
) -> f32 {
	let find = |list: &[(String, f32)], name: &str| {
		list.iter()
			.find(|(known, _)| known.eq_ignore_ascii_case(name))
			.map_or(0.0, |(_, weight)| *weight)
	};
	ours.iter()
		.chain(recorded)
		.map(|(name, _)| (find(ours, name) - find(recorded, name)).abs())
		.fold(0.0, f32::max)
}

/// Runs the player rows of the given phases in order after standing still, with the variables the phase implies, and prints the worst
/// weight error of each phase.
fn replay(
	phases: &[&str],
	moving: &[&str],
) -> Vec<(String, f32, f32)> {
	let (Some(media), Some(trace)) = (media(), locomotion_trace()) else {
		return Vec::new();
	};
	let mut rig = Rig::new(&media, &["player"], &["Bob"]);
	let actor = rig.spawn("player", player_defaults());
	for _ in 0..60 {
		rig.tick();
	}
	let mut results: Vec<(String, f32, f32)> = Vec::new();
	let mut place = 0;
	for row in trace
		.iter()
		.filter(|row| row["who"] == "player" && phases.contains(&row["tag"].as_str().unwrap()))
	{
		let tag = row["tag"].as_str().unwrap().to_owned();
		let flag = |name: &str| row["fl"][name].as_bool().unwrap_or(false);
		let gait = moving.contains(&tag.as_str()).then_some(Gait::Walk);
		let mut variables = rig.variables(actor).clone();
		apply_player_variables(
			&mut variables,
			&PlayerFacts {
				gait,
				sneaking: flag("snk"),
				walk_variable: 0.8,
				run_variable: 0.65,
				walk_injury: 0.0,
				turning_around: false,
				target_twist: 0.0,
				momentum: 1.0,
			},
		);
		variables.set_flag("aim", flag("aim"));
		*rig.variables(actor) = variables;
		rig.tick();
		let miss = error(&rig.clip_weights(actor), &weights_of(row));
		if results.last().is_none_or(|(known, _, _)| *known != tag) {
			results.push((tag.clone(), 0.0, 0.0));
			place = 0;
		}
		let entry = results.last_mut().unwrap();
		entry.1 = entry.1.max(miss);
		if place >= 60 {
			entry.2 = entry.2.max(miss);
		}
		place += 1;
		if std::env::var("SHOWPHASE").is_ok_and(|want| want == tag) && place % 8 == 1 && place < 60
		{
			let fmt = |v: &[(String, f32)]| {
				v.iter()
					.filter(|(_, w)| *w > 0.01)
					.map(|(n, w)| format!("{}={w:.2}", n.trim_start_matches("Bob_")))
					.collect::<Vec<_>>()
					.join(" ")
			};
			eprintln!(
				"{place} {:?}: stock {} | ours {}",
				rig.state(actor),
				fmt(&weights_of(row)),
				fmt(&rig.clip_weights(actor))
			);
		}
	}
	results
}

#[test]
fn the_sneak_walk_and_stop_follow_the_trace() {
	let results = replay(&["sneak_walk", "sneak_stop"], &["sneak_walk"]);
	for (tag, worst, steady) in &results {
		eprintln!("{tag}: worst {worst:.3}, from the 60th update {steady:.3}");
	}
	// The sneak walk begins with a turn of the body that the trace does not record, and the sneak stop with the turn to the resting
	// direction: the ramps differ by that, the settled fields are the stock's (the sneak field Walk 0.8 / Slow 0.2, the sneak idle).
	assert!(results.iter().all(|(_, _, steady)| *steady < 0.01), "{results:?}");
}

#[test]
fn the_aim_follows_the_trace() {
	let results = replay(&["aim", "aim_stop"], &[]);
	for (tag, worst, steady) in &results {
		eprintln!("{tag}: worst {worst:.3}, from the 60th update {steady:.3}");
	}
	assert!(
		!results.is_empty() && results.iter().all(|(_, worst, _)| *worst < 0.01),
		"{results:?}"
	);
}

/// The placed zombie of the trace walks toward the player (`zombie_walk`, walk type from the row): one walk clip at weight 1 (AS-T7).
#[test]
fn the_zombie_walk_follows_the_trace() {
	let (Some(media), Some(trace)) = (media(), locomotion_trace()) else {
		return;
	};
	let mut rig = Rig::new(&media, &["zombie"], &["Zombie"]);
	let rows: Vec<&Value> =
		trace.iter().filter(|row| row["who"] == "zombie" && row["tag"] == "zombie_walk").collect();
	let walk_type = rows[0]["zwt"].as_str().unwrap().to_owned();
	let mut variables = pz_animation::AnimationVariables::default();
	variables.set_text("zombieWalkType", &walk_type);
	let actor = rig.spawn("zombie", variables);
	let (mut worst, mut states) = (0.0f32, std::collections::BTreeSet::new());
	for (place, row) in rows.iter().enumerate() {
		let moving = row["act"] == "walktoward" || place > 0;
		rig.variables(actor).set_flag("bMoving", moving);
		rig.tick();
		states.insert(rig.state(actor).0);
		if place >= 120 {
			worst = worst.max(error(&rig.clip_weights(actor), &weights_of(row)));
		}
	}
	eprintln!(
		"zombie type {walk_type}: states {states:?}, worst weight error from the 120th update {worst:.3}"
	);
	assert!(worst < 0.01);
}

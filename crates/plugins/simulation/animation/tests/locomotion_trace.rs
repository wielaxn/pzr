//! The locomotion trace of the stock client (`anim_loco2`, `tests/oracle/anim/trace_locomotion.lua`): the player walks, runs, sprints and
//! stops in a free field, and the animator's tracks are recorded every update. The machine and the animator, fed the same flags, must
//! reproduce the action states and the track weights (animation-state AS-T1 to AS-T13).

mod support;

use pz_animation::AnimationVariables;
use pz_animation::logic::player_variables::{PlayerFacts, apply_player_variables, player_defaults};
use pz_animation::logic::turn_flags::{TurnAround, TurnAroundChange};
use pz_player::Gait;
use serde_json::Value;
use support::{Rig, locomotion_trace, media};

/// The rows of the player's locomotion phases (the turn, sneak and aim phases need variables the trace does not record).
const PHASES: [&str; 8] =
	["idle", "walk", "walk_stop", "run", "run_stop", "sprint", "sprint_stop", "walk2"];

fn player_rows(rows: &[Value]) -> Vec<&Value> {
	rows.iter()
		.filter(|row| row["who"] == "player" && PHASES.contains(&row["tag"].as_str().unwrap_or("")))
		.collect()
}

/// The variables the state of the stock player implies: the state name stands for the gait flags (the recorded flags lag the state by an
/// update or two).
fn variables_for_state(
	previous: &AnimationVariables,
	state: &str,
	walk: f32,
	run_variable: f32,
	twist: f32,
) -> AnimationVariables {
	let gait = match state {
		"movement" => Some(Gait::Walk),
		"run" => Some(Gait::Run),
		"sprint" => Some(Gait::Sprint),
		_ => None,
	};
	let mut variables = previous.clone();
	apply_player_variables(
		&mut variables,
		&PlayerFacts {
			gait,
			sneaking: false,
			walk_variable: walk,
			run_variable,
			walk_injury: 0.0,
			turning_around: false,
			target_twist: twist,
			momentum: 1.0,
		},
	);
	variables
}

fn flags_of(
	previous: &AnimationVariables,
	row: &Value,
) -> AnimationVariables {
	let flag = |name: &str| row["fl"][name].as_bool().unwrap_or(false);
	let mut variables = previous.clone();
	// The recorded `moving` flag is always false (the Lua call reads something else); the keys are held during the phases that name a gait.
	let keys_held = ["walk", "run", "sprint", "walk2"].contains(&row["tag"].as_str().unwrap_or(""));
	let gait = if !keys_held {
		None
	} else if flag("spr") {
		Some(Gait::Sprint)
	} else if flag("run") {
		Some(Gait::Run)
	} else {
		Some(Gait::Walk)
	};
	let walk = row["ws"].as_f64().unwrap_or(0.8) as f32;
	apply_player_variables(
		&mut variables,
		&PlayerFacts {
			gait,
			sneaking: false,
			walk_variable: walk,
			run_variable: walk,
			walk_injury: 0.0,
			turning_around: false,
			target_twist: row_twist(row),
			momentum: 1.0,
		},
	);
	variables
}

/// The stock player had stood for a while before the trace began: the idle node is at full weight.
fn warm_up(rig: &mut Rig) {
	for _ in 0..60 {
		rig.tick();
	}
}

/// The action state follows the recorded flags: it is the stock's state in all but the one or two updates at each change, where the
/// recorded flags are read at a different moment of the update than the machine runs.
#[test]
fn the_action_state_follows_the_recorded_flags() {
	let (Some(media), Some(trace)) = (media(), locomotion_trace()) else {
		return;
	};
	let rows = player_rows(&trace);
	let mut rig = Rig::new(&media, &["player"], &[]);
	let actor = rig.spawn("player", player_defaults());
	warm_up(&mut rig);
	let mut differing = 0;
	let mut worst_run = 0;
	let mut run = 0;
	for row in &rows {
		let next = flags_of(&rig.variables(actor), row);
		*rig.variables(actor) = next;
		rig.tick();
		let (state, _) = rig.state(actor);
		if state == row["act"].as_str().unwrap() {
			run = 0;
		} else {
			differing += 1;
			run += 1;
			worst_run = worst_run.max(run);
		}
	}
	eprintln!("{} rows, {differing} differ, longest run of differing rows {worst_run}", rows.len());
	assert!(worst_run <= 3, "the machine lags the stock by at most a few updates");
	assert!(differing * 100 < rows.len() * 3, "{differing} of {} rows differ", rows.len());
}

/// Per clip name, the weights of the oracle against ours, with the machine's state forced to the recorded one.
///
/// Verified to 0.02: the idle, the idle to walk ramp (AS-T10), the run start with its `Bob_IdleToRun` hand-over (AS-T11) and the sprint start
/// (AS-T13: the sprint passes through the held run node for one update, the idle-to-run clip never plays), and the steady fields (AS-T9).
/// The stops, with the turn of the body to its resting direction, are within 0.4.
#[test]
fn the_track_weights_follow_the_recorded_weights() {
	let (Some(media), Some(trace)) = (media(), locomotion_trace()) else {
		return;
	};
	let rows = player_rows(&trace);
	let mut rig = Rig::new(&media, &["player"], &["Bob"]);
	let actor = rig.spawn("player", player_defaults());
	warm_up(&mut rig);
	// (phase, worst error over the phase, worst error from the 100th update of the phase on)
	let mut phases: Vec<(String, f32, f32)> = Vec::new();
	let mut place_in_phase = 0;
	let mut last_tag = String::new();
	for row in &rows {
		let state = row["act"].as_str().unwrap();
		let run_variable = if state == "idle" || state == "movement" {
			0.65
		} else {
			row["ws"].as_f64().unwrap() as f32
		};
		let walk = row["ws"].as_f64().unwrap() as f32;
		if row["tag"].as_str().unwrap() != last_tag && (state == "run" || state == "sprint") {
			// The first recorded update of a run or a sprint is the second of the state: the keys went down one update before the first row.
			let before = variables_for_state(
				&rig.variables(actor),
				"run",
				walk,
				run_variable,
				row_twist(row),
			);
			*rig.variables(actor) = before;
			rig.tick();
		}
		let next =
			variables_for_state(&rig.variables(actor), state, walk, run_variable, row_twist(row));
		*rig.variables(actor) = next;
		rig.tick();
		// The turning clips come from the turning variables, which the trace does not record: they are left out of the comparison.
		let ours: Vec<(String, f32)> = rig.clip_weights(actor).into_iter().collect();
		let mut recorded: Vec<(String, f32)> = Vec::new();
		for track in row["tr"].as_array().unwrap() {
			let (name, weight) =
				(track[2].as_str().unwrap().to_owned(), track[4].as_f64().unwrap() as f32);
			match recorded.iter_mut().find(|(known, _)| *known == name) {
				Some((_, total)) => *total += weight,
				None => recorded.push((name, weight)),
			}
		}
		let error = weight_error(&ours, &recorded);
		if std::env::var("SHOWPHASE").is_ok_and(|want| want == row["tag"].as_str().unwrap())
			&& place_in_phase < 14
		{
			let fmt = |v: &[(String, f32)]| {
				v.iter()
					.filter(|(_, w)| *w > 0.001)
					.map(|(n, w)| format!("{}={w:.3}", n.trim_start_matches("Bob_")))
					.collect::<Vec<_>>()
					.join(" ")
			};
			eprintln!("{place_in_phase} {state}: stock {} | ours {}", fmt(&recorded), fmt(&ours));
		}
		let tag = row["tag"].as_str().unwrap().to_owned();
		if tag != last_tag {
			place_in_phase = 0;
			last_tag = tag.clone();
			phases.push((tag, 0.0, 0.0));
		}
		let phase = phases.last_mut().unwrap();
		phase.1 = phase.1.max(error);
		if place_in_phase >= 100 {
			phase.2 = phase.2.max(error);
		}
		place_in_phase += 1;
	}
	for (tag, worst, steady) in &phases {
		eprintln!("{tag}: worst weight error {worst:.3}, from the 100th update {steady:.3}");
	}
	let worst_of = |tag: &str| {
		phases
			.iter()
			.filter(|(name, _, _)| name == tag)
			.map(|(_, worst, _)| *worst)
			.fold(0.0, f32::max)
	};
	for tag in ["idle", "walk", "walk2", "run", "sprint"] {
		assert!(worst_of(tag) < 0.02, "{tag}: {}", worst_of(tag));
	}
	// The stops include the turn of the body to its resting direction, whose clip rises a little differently (the turn variables are read
	// from the recorded body and facing angles).
	assert!(
		worst_of("walk_stop") < 0.3 && worst_of("run_stop") < 0.4 && worst_of("sprint_stop") < 0.3
	);
	for (tag, _, steady) in &phases {
		assert!(*steady < 0.01, "{tag} settles to the recorded weights: {steady}");
	}
}

/// The largest difference between the weights of a clip in the two lists (a clip missing from one list weighs 0 there).
fn weight_error(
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

/// The movement of each update of the animator equals the recorded movement of the stock (`getDeferredMovement`, whose length is the speed
/// of that update): the start-up of the walk, the run and the sprint comes out of the clips (client-rates G4 needs no curve of its own).
#[test]
fn the_start_up_movement_equals_the_recorded_movement() {
	let (Some(media), Some(trace)) = (media(), locomotion_trace()) else {
		return;
	};
	let rows = player_rows(&trace);
	let mut rig = Rig::new(&media, &["player"], &["Bob"]);
	let actor = rig.spawn("player", player_defaults());
	warm_up(&mut rig);
	let mut last_tag = String::new();
	let mut place_in_phase = 0;
	let mut worst: Vec<(String, f32)> = Vec::new();
	let mut distances: Vec<(String, f32, f32)> = Vec::new();
	for row in &rows {
		let state = row["act"].as_str().unwrap();
		let walk = row["ws"].as_f64().unwrap() as f32;
		let tag = row["tag"].as_str().unwrap().to_owned();
		if tag != last_tag && (state == "run" || state == "sprint") {
			let before =
				variables_for_state(&rig.variables(actor), "run", walk, walk, row_twist(row));
			*rig.variables(actor) = before;
			rig.tick();
		}
		if tag != last_tag && tag.ends_with("_stop") {
			// The keys went up one update before the first recorded row of a stop.
			let before =
				variables_for_state(&rig.variables(actor), state, walk, walk, row_twist(row));
			*rig.variables(actor) = before;
			rig.tick();
		}
		let run_variable = if state == "idle" || state == "movement" {
			0.65
		} else {
			walk
		};
		let next =
			variables_for_state(&rig.variables(actor), state, walk, run_variable, row_twist(row));
		*rig.variables(actor) = next;
		rig.tick();
		if tag != last_tag {
			place_in_phase = 0;
			last_tag = tag.clone();
			worst.push((tag.clone(), 0.0));
			distances.push((tag.clone(), 0.0, 0.0));
		}
		if place_in_phase < 90 {
			let recorded =
				row["dm"][0].as_f64().unwrap().hypot(row["dm"][1].as_f64().unwrap()) as f32;
			let ours = rig.motion(actor).local[0].hypot(rig.motion(actor).local[1]);
			if place_in_phase == 12 {
				eprintln!("{tag} update 12: ours {ours:.5} recorded {recorded:.5}");
			}
			if std::env::var("SHOWMOVE").is_ok_and(|w| w == tag)
				&& place_in_phase < 45
				&& place_in_phase % 3 == 0
			{
				eprintln!(
					"{place_in_phase} ours {ours:.4} stock {recorded:.4} twist {:.0} tracks {:?}",
					row_twist(row),
					rig.clip_weights(actor)
						.iter()
						.filter(|(_, w)| *w > 0.01)
						.map(|(n, w)| format!("{n}={w:.2}"))
						.collect::<Vec<_>>()
				);
			}
			let entry = worst.last_mut().unwrap();
			entry.1 = entry.1.max((ours - recorded).abs());
			let total = distances.last_mut().unwrap();
			total.1 += ours;
			total.2 += recorded;
		}
		place_in_phase += 1;
	}
	for (tag, error) in &worst {
		eprintln!("{tag}: worst movement difference over the first 90 updates {error:.6} tile");
	}
	// The distance moved in the 90 updates of each phase, which for the stops is the distance the player slides after the keys are released
	// (the clips' stop and the body's turn to its resting direction).
	for (tag, ours, stock) in &distances {
		eprintln!(
			"{tag}: distance over the first 90 updates, ours {ours:.3} stock {stock:.3} tiles ({:+.1} %)",
			(ours / stock.max(1e-6) - 1.0) * 100.0
		);
		assert!(*stock < 0.01 || (ours - stock).abs() < 0.2, "{tag}: {ours} against {stock}");
	}
	for (tag, error) in
		worst.iter().filter(|(tag, _)| ["walk", "run", "sprint"].contains(&tag.as_str()))
	{
		assert!(*error < 0.004, "{tag}: {error}");
	}
}

/// The turn of 180 degrees while walking (AS-T12): the sub-layer of the turn clips takes over from the walk field while the body turns.
#[test]
fn the_turn_around_while_walking_plays_the_recorded_clips() {
	let (Some(media), Some(trace)) = (media(), locomotion_trace()) else {
		return;
	};
	let mut rig = Rig::new(&media, &["player"], &["Bob"]);
	let actor = rig.spawn("player", player_defaults());
	warm_up(&mut rig);
	let rows: Vec<&Value> = trace
		.iter()
		.filter(|row| {
			row["who"] == "player" && ["walk2", "turn_back"].contains(&row["tag"].as_str().unwrap())
		})
		.collect();
	let mut turn_around = TurnAround::DOWN;
	let mut first_rotation: Option<pz_skeleton::Quat> = None;
	let mut worst_drawn_turn: f32 = 0.0;
	let mut worst_after_start: f32 = 0.0;
	let mut worst_movement: f32 = 0.0;
	let mut worst_turn: f32 = 0.0;
	let (mut turn_rows, mut turn_rows_close) = (0, 0);
	let mut worst_turn_weight: f32 = 0.0;
	let mut place = 0;
	for row in &rows {
		let tag = row["tag"].as_str().unwrap();
		let body = row["aa"].as_f64().unwrap();
		let target = row["ang"].as_f64().unwrap();
		let twist = shortest_degrees(body, target);
		let mut variables = rig.variables(actor).clone();
		let (now, _) = if tag == "turn_back" {
			turn_around.next(twist.abs() > 1.0, twist as f32, target as f32)
		} else {
			(TurnAround::DOWN, TurnAroundChange::None)
		};
		turn_around = now;
		let turning = now.up;
		let began = apply_player_variables(
			&mut variables,
			&PlayerFacts {
				gait: Some(Gait::Walk),
				sneaking: false,
				walk_variable: 0.8,
				run_variable: 0.65,
				walk_injury: 0.0,
				turning_around: turning,
				target_twist: twist as f32,
				momentum: 1.0,
			},
		);
		*rig.variables(actor) = variables;
		if began {
			rig.runner
				.world
				.get::<&mut pz_animation::ReportedEvents>(actor)
				.unwrap()
				.report("Turn180Started");
		}
		rig.tick();
		let bone_rotation = {
			let clips = rig.runner.resources.read::<pz_animation::ClipStore>().unwrap();
			let bone = clips.skeleton().unwrap().index_of("Bip01").unwrap();
			rig.runner
				.world
				.get::<&pz_animation::AnimationPose>(actor)
				.unwrap()
				.0
				.as_ref()
				.map(|pose| pose[bone].rotation)
		};
		if let Some(rotation) = bone_rotation {
			let first = *first_rotation.get_or_insert(rotation);
			let turned = (2.0
				* (rotation * first.inverse()).z.atan2((rotation * first.inverse()).w))
			.to_degrees()
			.abs();
			worst_drawn_turn = worst_drawn_turn.max(if turned > 180.0 {
				360.0 - turned
			} else {
				turned
			});
		}
		if tag == "turn_back" {
			let ours: Vec<(String, f32)> = rig.clip_weights(actor);
			let recorded: Vec<(String, f32)> = row["tr"]
				.as_array()
				.unwrap()
				.iter()
				.map(|t| (t[2].as_str().unwrap().to_owned(), t[4].as_f64().unwrap() as f32))
				.collect();
			let error = weight_error(&ours, &recorded);
			if std::env::var("SHOWPHASE").is_ok_and(|want| want == "turn_back")
				&& place < 40
				&& place % 2 == 0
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
					fmt(&recorded),
					fmt(&ours)
				);
			}
			if place > 6 {
				worst_after_start = worst_after_start.max(error);
				let recorded =
					row["dm"][0].as_f64().unwrap().hypot(row["dm"][1].as_f64().unwrap()) as f32;
				let motion = rig.motion(actor);
				worst_movement =
					worst_movement.max((motion.local[0].hypot(motion.local[1]) - recorded).abs());
				let turn = row["dad"].as_f64().unwrap() as f32;
				worst_turn = worst_turn.max((motion.rotation.to_degrees() - turn).abs());
				turn_rows += 1;
				turn_rows_close += usize::from((motion.rotation.to_degrees() - turn).abs() < 0.4);
				worst_turn_weight = worst_turn_weight
					.max((motion.rotation_weight - row["daw"].as_f64().unwrap() as f32).abs());
			}
			place += 1;
		}
	}
	eprintln!(
		"turn around: worst weight error after the first updates {worst_after_start:.3}, worst movement difference {worst_movement:.4} tile, deferred turn {worst_turn:.2} degrees and weight {worst_turn_weight:.2} off"
	);
	// The first six updates differ: the stock begins the turn on the idle-to-walk turn clips (its momentum has dropped), ours on the walk's.
	assert!(worst_after_start < 0.3, "{worst_after_start}");
	assert!(worst_movement < 0.012, "{worst_movement}");
	// The turn the clips give each update, with the rotation scale 1.1: the stock's deferred angle delta within 0.4 degree in nine updates
	// of ten; the others are the hand-over at either end, which is one or two updates apart.
	eprintln!(
		"{turn_rows_close} of {turn_rows} updates within 0.4 degree; the drawn root bone turns at most {worst_drawn_turn:.1} degrees about the vertical"
	);
	// AC20: the body angle shows the turn, the pose does not (the clip itself turns the root bone by 180 degrees).
	assert!(worst_drawn_turn < 25.0, "{worst_drawn_turn}");
	assert!(turn_rows_close * 10 >= turn_rows * 8, "{turn_rows_close} of {turn_rows}");
}

/// The signed angle from `from` to `to` the short way round, in degrees.
fn shortest_degrees(
	from: f64,
	to: f64,
) -> f64 {
	let mut difference = (to - from).rem_euclid(360.0);
	if difference > 180.0 {
		difference -= 360.0;
	}
	difference
}

/// The angle from the body to the facing of the row, in degrees (turn-arounds are not marked here: the rows of the locomotion phases turn by
/// at most 90 degrees).
fn row_twist(row: &Value) -> f32 {
	shortest_degrees(row["aa"].as_f64().unwrap(), row["ang"].as_f64().unwrap()) as f32
}

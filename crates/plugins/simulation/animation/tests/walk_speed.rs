//! The walking speed of the clips against the measured speeds (animation-clips AC17, AC17b; client-rates G2, Z1), through the scheduler.

mod support;

use pz_animation::AnimationVariables;
use pz_animation::logic::player_variables::{PlayerFacts, apply_player_variables, player_defaults};
use pz_player::Gait;
use pz_player::logic::speed::{SpeedInputs, steady_speed as fitted_speed};
use support::{Rig, media};

/// Steady state of a player gait: the variables set, the machine and the animator run for `ticks`, then the median speed of the last
/// updates in tiles a second.
fn steady_speed(
	rig: &mut Rig,
	variables: AnimationVariables,
	ticks: usize,
) -> f32 {
	let actor = rig.spawn("player", variables);
	let mut speeds = Vec::new();
	for tick in 0..ticks {
		rig.tick();
		if tick + 20 >= ticks {
			speeds.push(rig.motion(actor).speed());
		}
	}
	speeds.sort_by(f32::total_cmp);
	speeds[speeds.len() / 2]
}

fn gait(
	flag: &str,
	walk: f32,
	run: f32,
) -> AnimationVariables {
	let mut variables = player_defaults();
	let gait = match flag {
		"isRunning" => Some(Gait::Run),
		"isSprinting" => Some(Gait::Sprint),
		_ => Some(Gait::Walk),
	};
	let facts = PlayerFacts {
		gait,
		sneaking: false,
		walk_variable: walk,
		run_variable: run,
		walk_injury: 0.0,
		turning_around: false,
		target_twist: 0.0,
		momentum: 1.0,
	};
	// A sprint from rest shows as a run for one update: apply twice, the gait has been going.
	apply_player_variables(&mut variables, &facts);
	apply_player_variables(&mut variables, &facts);
	variables
}

fn fitted(
	gait: Gait,
	walk: f64,
	run: f64,
) -> f32 {
	fitted_speed(&SpeedInputs {
		gait,
		sneaking: false,
		walk_variable: walk,
		run_variable: run,
		walk_injury: 0.0,
	}) as f32
}

/// Animation-clips AC17: the player's speed is the clips' travel times the motion scale times the playing speed; the speed variable only
/// moves the blend. Against the fitted lines of client-rates G2 (the reference of `pz-player`) within the 3 percent of the task.
#[test]
fn the_player_walks_runs_and_sprints_at_the_fitted_speeds_within_three_percent() {
	let Some(media) = media() else {
		return;
	};
	let mut rig = Rig::new(&media, &["player"], &["Bob"]);
	let mut worst: f32 = 0.0;
	let mut check = |label: String, got: f32, line: f32| {
		let error = got / line - 1.0;
		eprintln!("{label}: clips {got:.4} line {line:.4} error {:+.2} %", error * 100.0);
		worst = worst.max(error.abs());
		assert!(error.abs() < 0.03, "{label}: {got} against {line}");
	};
	for walk in [0.2, 0.393, 0.511, 0.65, 0.8, 1.0] {
		let got = steady_speed(&mut rig, gait("isMoving", walk, 0.65), 240);
		check(format!("walk {walk}"), got, fitted(Gait::Walk, f64::from(walk), 0.65));
	}
	for run in [0.03, 0.266, 0.384, 0.5, 0.65, 0.9, 1.0] {
		let got = steady_speed(&mut rig, gait("isRunning", 0.8, run), 240);
		check(format!("run {run}"), got, fitted(Gait::Run, 0.8, f64::from(run)));
	}
	for run in [0.5, 0.65, 0.9, 1.0] {
		let got = steady_speed(&mut rig, gait("isSprinting", 0.8, run), 240);
		check(format!("sprint {run}"), got, fitted(Gait::Sprint, 0.8, f64::from(run)));
	}
	eprintln!("worst error {:.2} %", worst * 100.0);
}

/// Animation-clips AC17b and client-rates Z1: the zombie walk types move at the clip travel of their nodes, within 1 percent.
#[test]
fn the_zombie_walk_types_move_at_the_measured_speeds_within_one_percent() {
	let Some(media) = media() else {
		return;
	};
	let mut rig = Rig::new(&media, &["zombie"], &["Zombie"]);
	let rows = [
		("1", 1.217),
		("3", 1.269),
		("4", 1.428),
		("5", 1.459),
		("sprint1", 3.629),
		("slow1", 0.469),
		("slow2", 0.639),
		("slow3", 0.425),
	];
	for (walk_type, measured) in rows {
		let mut variables = AnimationVariables::default();
		variables.set_flag("bMoving", true);
		variables.set_text("zombieWalkType", walk_type);
		// The zombie code sets `shouldSprint` for the sprinter types; the nodes of the same type that walk say it is false.
		variables.set_flag("shouldSprint", walk_type.starts_with("sprint"));
		let actor = rig.spawn("zombie", variables);
		for _ in 0..240 {
			rig.tick();
		}
		let (state, _) = rig.state(actor);
		let got = rig.motion(actor).speed();
		let error = got / measured - 1.0;
		eprintln!(
			"zombie type {walk_type} in {state}: clips {got:.4} measured {measured} error {:+.2} %",
			error * 100.0
		);
		assert_eq!(state, "walktoward");
		assert!(error.abs() < 0.01, "type {walk_type}: {got} against {measured}");
		rig.runner.world.despawn(actor).unwrap();
	}
}

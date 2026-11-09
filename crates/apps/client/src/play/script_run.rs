//! A scripted run without a window (`--input-script`): the single-player game steps one update at a time with the keys the script holds at
//! that update, then leaves in order. The position log (`--position-log`) is the record of it. The same file drives the stock replay, so
//! the two logs line up by update (`tools/parity/player_motion/`).

use std::path::Path;
use std::time::Duration;

use pz_camera::logic::actions::HeldGaitKeys;
use pz_camera::logic::camera::HeldDirections;
use pz_render_shared::projection::FollowedPosition;

use crate::args::ClientRun;
use crate::logic::input_script::{InputScript, ScriptKeys};
use crate::play::script_window::ScriptedPlay;
use crate::play::{self, CameraFacts, Play, PlayInput};

/// One update of the game's fixed rate (60 a second), a hair over so that every step runs exactly one.
const ONE_UPDATE: Duration = Duration::from_nanos(16_666_667);
/// The zoom the log notes: the picture is not drawn, so it is the stock's resting zoom.
const NOTED_ZOOM: f32 = 1.0;

/// Reads the script file.
pub fn read_script(path: &Path) -> Result<InputScript, String> {
	let text = std::fs::read_to_string(path)
		.map_err(|why| format!("cannot read the input script {}: {why}", path.display()))?;
	InputScript::parse(&text).map_err(|why| format!("{}: {why}", path.display()))
}

/// What the keys of one update make of the game's input: the edges (a key that went down since the last update) are what the toggle
/// options of run, sprint and sneak act on.
pub fn input_for(
	now: ScriptKeys,
	before: ScriptKeys,
	at: (f64, f64),
) -> PlayInput {
	PlayInput {
		held: HeldDirections {
			up: now.forward,
			down: now.backward,
			left: now.left,
			right: now.right,
		},
		gait: HeldGaitKeys {
			run: now.run,
			sprint: now.sprint,
			run_pressed: now.run && !before.run,
			sprint_pressed: now.sprint && !before.sprint,
			sneak: now.sneak,
			sneak_pressed: now.sneak != before.sneak,
		},
		elapsed: ONE_UPDATE,
		camera: CameraFacts {
			zoom: NOTED_ZOOM,
			aiming: now.aim,
			aim_point: now.aim_point(at),
			..CameraFacts::default()
		},
	}
}

/// Runs one update with `now` held and checks that exactly one update ran. Returns where the character is after it (`at` when the game says
/// nothing).
fn step_once(
	game: &mut dyn Play,
	now: ScriptKeys,
	before: ScriptKeys,
	at: (f64, f64),
) -> Result<(f64, f64), String> {
	let ticks = |game: &dyn Play| game.summary()["ticks"].as_u64().unwrap_or(0);
	let first = ticks(game);
	let placed = game.step(input_for(now, before, at));
	match ticks(game) - first {
		1 => Ok(placed.map_or(at, |place| {
			let shown = place.shown();
			(shown.x, shown.y)
		})),
		other => Err(format!("a step ran {other} updates, not one")),
	}
}

/// The game of a script for the window: the single-player game at the script's start place, wrapped to play the script one update a frame.
pub fn start_scripted(
	client: &ClientRun,
	script: InputScript,
	x: f64,
	y: f64,
	level: i32,
) -> Result<Option<Box<dyn Play>>, String> {
	let at = FollowedPosition {
		x,
		y,
		level: f64::from(level),
	};
	let game = play::start(client, at)?
		.ok_or("--input-script needs a game of its own: add --single-player")?;
	Ok(Some(Box::new(ScriptedPlay::new(game, script, client.step_to))))
}

/// Plays the script: the settle with no keys, then every update of the script. Returns the number of updates run in all.
pub fn run_script(
	client: &ClientRun,
	script: &InputScript,
) -> Result<u64, String> {
	let (x, y, level) = script.start;
	let at = FollowedPosition {
		x,
		y,
		level: f64::from(level),
	};
	let mut game = play::start(client, at)?
		.ok_or("--input-script needs a game of its own: add --single-player")?;
	let mut before = ScriptKeys::default();
	let mut at = (x, y);
	for update in -(script.settle as i64)..script.updates as i64 {
		let now = script.keys_at(update);
		at = step_once(game.as_mut(), now, before, at)?;
		before = now;
	}
	game.finish();
	Ok(script.settle + script.updates)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_key_going_down_is_an_edge_for_the_toggle_options() {
		let none = ScriptKeys::default();
		let running = ScriptKeys::from_letters("RD").unwrap();
		let input = input_for(running, none, (0.0, 0.0));
		assert!(input.gait.run && input.gait.run_pressed && !input.gait.sprint_pressed);
		assert!(input.held.right && !input.held.left);
		let held = input_for(running, running, (0.0, 0.0));
		assert!(held.gait.run && !held.gait.run_pressed);
	}

	#[test]
	fn the_sneak_key_edge_is_a_press_both_ways() {
		let none = ScriptKeys::default();
		let sneaking = ScriptKeys::from_letters("C").unwrap();
		assert!(input_for(sneaking, none, (0.0, 0.0)).gait.sneak_pressed);
		assert!(input_for(none, sneaking, (0.0, 0.0)).gait.sneak_pressed);
		assert!(!input_for(sneaking, sneaking, (0.0, 0.0)).gait.sneak_pressed);
	}
}

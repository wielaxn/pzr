//! The side of the turn-around clip the stock plays at a key change (animation-state AS25a), replayed over every golden run that has key
//! changes (`.local/golden/player_motion/{core-b, mash-a, circle-a, circle-b, adspam-a, adspam-b, adspam-c, owner2-a}`): the twist is
//! rebuilt with the engine's own wanted angle and shortest angle from the logged body angle and the keys, and its sign must be the side of
//! the clip that was born. Skipped when the goldens are missing.

use std::collections::BTreeSet;
use std::f32::consts::PI;

use pz_animation::logic::turn_flags::degrees_of;
use pz_core::local_config::repo_root;
use pz_player::logic::keys::MoveKeys;
use pz_player::logic::shortest_angle::closest;
use serde_json::Value;

const FOLDERS: [&str; 8] =
	["core-b", "mash-a", "circle-a", "circle-b", "adspam-a", "adspam-b", "adspam-c", "owner2-a"];

/// Updates after a key change in which the first new turn-around clip is looked for (the key change's own update included).
const WINDOW: usize = 4;

/// Key changes between opposite key sets with one new clip, all judged (AS25a: the check).
const REVERSAL_ROWS: usize = 6_879;
/// Other key changes with one new clip (AS25a: `--all-births`).
const OTHER_ROWS: usize = 2_604;
/// The twists that are an exact half turn (D to A 16, A to D 29), all of which are the left clip.
const HALF_TURN_ROWS: usize = 45;

/// The key sets in sorted spelling.
const KEY_SETS: [&str; 8] = ["W", "S", "A", "D", "AW", "DW", "AS", "DS"];
const OPPOSITE: [(&str, &str); 8] = [
	("D", "A"),
	("A", "D"),
	("W", "S"),
	("S", "W"),
	("AW", "DS"),
	("DS", "AW"),
	("DW", "AS"),
	("AS", "DW"),
];

fn wanted_angle(
	letters: &str,
	running: bool,
) -> f32 {
	let held = |letter: char| letters.contains(letter);
	MoveKeys {
		forward: held('W'),
		backward: held('S'),
		left: held('A'),
		right: held('D'),
	}
	.wanted_angle(running)
	.expect("a key set gives a direction")
}

/// The radian angle a logged degree value stands for: a key set's own when it is one, else the float radian nearest to the degrees that
/// prints to them.
fn radians_of(degrees_text: &str) -> f32 {
	let degrees = degrees_text.parse::<f64>().expect("a number") as f32;
	for letters in KEY_SETS {
		for running in [false, true] {
			let radians = wanted_angle(letters, running);
			if degrees_of(radians) == degrees {
				return radians;
			}
		}
	}
	let exact = f64::from(degrees) / f64::from(degrees_of(1.0));
	let guess = degrees / degrees_of(1.0);
	let near = |candidate: f32| (f64::from(candidate) - exact).abs();
	(-4i32..=4)
		.map(|step| f32::from_bits(guess.to_bits().wrapping_add_signed(step)))
		.filter(|candidate| degrees_of(*candidate) == degrees)
		.min_by(|a, b| near(*a).total_cmp(&near(*b)))
		.unwrap_or(guess)
}

fn movement(keys: &str) -> String {
	let mut letters: Vec<char> = keys.chars().filter(|letter| "WASD".contains(*letter)).collect();
	letters.sort_unstable();
	letters.into_iter().collect()
}

fn variable<'a>(
	row: &'a Value,
	name: &str,
) -> &'a str {
	row["anim"]["debug_vars"][name].as_str().unwrap_or("0")
}

/// The side of a turn-around node by its name (`turn_run_180L`), or `None` for any other node.
fn turn_side(name: &str) -> Option<char> {
	let named_turn = name.starts_with("turn_");
	['L', 'R'].into_iter().find(|side| named_turn && name.ends_with(&format!("180{side}")))
}

/// The sides of the turn-around clips in the layers above the root.
fn turn_sides(row: &Value) -> BTreeSet<char> {
	let layers = row["anim"]["layers"].as_array().map_or(&[][..], Vec::as_slice);
	layers
		.iter()
		.skip(1)
		.flat_map(|layer| layer["nodes"].as_array().into_iter().flatten())
		.filter_map(Value::as_str)
		.filter_map(turn_side)
		.collect()
}

/// The sign of the twist the animator reads in update `at` (-1 left, +1 right, 0 none) and whether it is an exact half turn: the twist of
/// the body at the end of the update before to the angle the keys give when that changed, else the one the body step left.
fn seen_twist(
	rows: &[Value],
	at: usize,
) -> (i32, bool) {
	let (now, before) = (&rows[at], &rows[at - 1]);
	let target = radians_of(variable(now, "angle"));
	if target != radians_of(variable(before, "angle")) {
		let twist = closest(radians_of(variable(before, "animangle")), target);
		return (sign(twist), twist.abs() == PI);
	}
	let left_over = variable(before, "targettwist").parse::<f64>().expect("a number") as f32;
	(sign(left_over), false)
}

fn sign(value: f32) -> i32 {
	i32::from(value > 0.0) - i32::from(value < 0.0)
}

/// The first update from `start` that makes a turn-around clip that was not there in the update before, with its sides.
fn first_birth(
	rows: &[Value],
	start: usize,
) -> Option<(usize, BTreeSet<char>)> {
	(start..(start + WINDOW).min(rows.len())).find_map(|at| {
		let new: BTreeSet<char> =
			turn_sides(&rows[at]).difference(&turn_sides(&rows[at - 1])).copied().collect();
		(!new.is_empty()).then_some((at, new))
	})
}

#[derive(Default)]
struct Counts {
	reversal_rows: usize,
	reversal_agree: usize,
	other_rows: usize,
	other_agree: usize,
	half_turns: usize,
	half_turns_left: usize,
}

fn runs() -> Vec<Vec<Value>> {
	let mut runs = Vec::new();
	for folder in FOLDERS {
		let Ok(entries) =
			std::fs::read_dir(repo_root().join(format!(".local/golden/player_motion/{folder}")))
		else {
			continue;
		};
		let mut paths: Vec<_> = entries.flatten().map(|entry| entry.path()).collect();
		paths.sort();
		for path in paths.iter().filter(|path| path.extension().is_some_and(|e| e == "jsonl")) {
			let Ok(text) = std::fs::read_to_string(path) else {
				continue;
			};
			let rows: Vec<Value> = text
				.lines()
				.filter_map(|line| serde_json::from_str(line).ok())
				.filter(|row: &Value| row["kind"] == "update")
				.collect();
			runs.push(rows);
		}
	}
	runs
}

fn judge_run(
	rows: &[Value],
	counts: &mut Counts,
) {
	for index in 1..rows.len().saturating_sub(WINDOW) {
		let before = movement(rows[index - 1]["keys"].as_str().unwrap_or(""));
		let after = movement(rows[index]["keys"].as_str().unwrap_or(""));
		if before.is_empty() || after.is_empty() || before == after {
			continue;
		}
		let reversal = OPPOSITE.contains(&(before.as_str(), after.as_str()));
		let Some((born, sides)) = first_birth(rows, index).filter(|(_, sides)| sides.len() == 1)
		else {
			continue;
		};
		let (twist_sign, half_turn) = seen_twist(rows, born);
		let shown_left = sides.contains(&'L');
		let agrees = twist_sign != 0 && (twist_sign < 0) == shown_left;
		if reversal {
			counts.reversal_rows += 1;
			counts.reversal_agree += usize::from(agrees);
		} else {
			counts.other_rows += 1;
			counts.other_agree += usize::from(agrees);
		}
		if reversal && half_turn {
			counts.half_turns += 1;
			counts.half_turns_left += usize::from(shown_left);
		}
	}
}

#[test]
fn the_side_of_every_new_turn_clip_at_a_key_change_is_the_stocks() {
	let runs = runs();
	if runs.is_empty() {
		return;
	}
	let mut counts = Counts::default();
	for rows in &runs {
		judge_run(rows, &mut counts);
	}
	eprintln!(
		"reversals {} of {}, other key changes {} of {}, half turns {} of {} left",
		counts.reversal_agree,
		counts.reversal_rows,
		counts.other_agree,
		counts.other_rows,
		counts.half_turns_left,
		counts.half_turns
	);
	assert_eq!(counts.reversal_rows, REVERSAL_ROWS);
	assert_eq!(counts.reversal_agree, REVERSAL_ROWS);
	assert_eq!(counts.other_rows, OTHER_ROWS);
	assert_eq!(counts.other_agree, OTHER_ROWS);
	assert_eq!(counts.half_turns, HALF_TURN_ROWS);
	assert_eq!(counts.half_turns_left, HALF_TURN_ROWS);
}

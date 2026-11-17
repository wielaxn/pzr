//! The player against a wall of the real map while the keys are wiggled: alternating taps of two keys, pressing in and releasing again,
//! sliding along the wall with small changes of direction, walking, running and sprinting, with the animation plugin (the clips move the
//! player) and without it (the fitted lines). The simulated place must never be beyond the wall's line, and the least distance from it is
//! reported. Needs the local install; says so and passes without.

use std::time::Duration;

use pz_camera::logic::actions::HeldGaitKeys;
use pz_camera::logic::camera::HeldDirections;
use pz_client::args::Args;
use pz_client::play::{self, CameraFacts, Play, PlayInput};
use pz_core::local_config::oracle_install;
use pz_render_shared::projection::FollowedPosition;

const TICK: Duration = Duration::from_nanos(16_666_667);

/// A wall to wiggle against: where the player starts, which way it faces the wall, and the wall's line.
struct Wall {
	name: &'static str,
	start: (f64, f64),
	/// The coordinate of the wall's line, and whether it is x (a wall running north-south) or y.
	line: f64,
	on_x: bool,
	/// The wall's extent along its line; beyond it the player walks round the end, which is not a crossing.
	extent: (f64, f64),
	/// The player starts on the smaller side of the line.
	from_below: bool,
	/// The wall is a low fence the stock's player vaults when it runs or sprints into it (player-traversal TV1, TV2): only a walk is stopped by it.
	hoppable: bool,
	/// The direction into the wall, its two neighbours, and the two along it.
	toward: &'static str,
	neighbours: [&'static str; 2],
	along: [&'static str; 2],
}

/// The west face of the house wall of the collision probes (x = 10725), approached from the west.
const HOUSE_WALL: Wall = Wall {
	name: "house wall (x)",
	start: (10722.0, 10271.5),
	line: 10725.0,
	on_x: true,
	extent: (10266.0, 10276.0),
	from_below: true,
	hoppable: false,
	toward: "E",
	neighbours: ["NE", "SE"],
	along: ["N", "S"],
};
/// The chain-link fence north of the scene's start (y = 9373), approached from the south.
const START_WALL: Wall = Wall {
	name: "start wall (y)",
	start: (10690.5, 9377.5),
	line: 9373.0,
	on_x: false,
	extent: (10680.0, 10720.0),
	from_below: false,
	hoppable: true,
	toward: "N",
	neighbours: ["NE", "NW"],
	along: ["E", "W"],
};

fn keys_for(direction: &str) -> HeldDirections {
	let (up, down, left, right) = match direction {
		"N" => (true, false, false, true),
		"NE" => (false, false, false, true),
		"E" => (false, true, false, true),
		"SE" => (false, true, false, false),
		"S" => (false, true, true, false),
		"SW" => (false, false, true, false),
		"W" => (true, false, true, false),
		"NW" => (true, false, false, false),
		"" => (false, false, false, false),
		other => panic!("no direction {other}"),
	};
	HeldDirections {
		up,
		down,
		left,
		right,
	}
}

fn opposite(direction: &str) -> &'static str {
	match direction {
		"N" => "S",
		"NE" => "SW",
		"E" => "W",
		"SE" => "NW",
		"S" => "N",
		"SW" => "NE",
		"W" => "E",
		_ => "SE",
	}
}

/// The game, started at `at`; `None` (with a message) without an install.
fn game_at(
	at: (f64, f64),
	animated: bool,
	faithful: bool,
) -> Option<Box<dyn Play>> {
	if oracle_install().is_err() {
		eprintln!("skipped: no local install");
		return None;
	}
	let mut arguments = vec!["pz-client", "pzr", "play"];
	if !animated {
		arguments.push("--no-animation");
	}
	if faithful {
		// the stock's collision: no wall clearance (Q302 is off in the faithful profile)
		arguments.extend(["--profile", "faithful"]);
	}
	let run = Args::try_parse_from(arguments).expect("arguments").into_run().expect("a run");
	let start = FollowedPosition {
		x: at.0,
		y: at.1,
		level: 0.0,
	};
	Some(play::start(&run, start).expect("the game starts").expect("a single-player game"))
}

fn place(game: &dyn Play) -> (f64, f64) {
	let summary = game.summary();
	let at = summary["player"].as_array().expect("the player stands somewhere");
	(at[0].as_f64().expect("x"), at[1].as_f64().expect("y"))
}

/// How far the player is from the wall's line on the side it started on (negative beyond it).
fn gap(
	wall: &Wall,
	at: (f64, f64),
) -> f64 {
	let coordinate = if wall.on_x {
		at.0
	} else {
		at.1
	};
	if wall.from_below {
		wall.line - coordinate
	} else {
		coordinate - wall.line
	}
}

/// One piece of a key sequence: the direction held (empty for none) and for how many updates.
type Piece = (&'static str, usize);

/// What a sequence did to the player.
#[derive(Debug)]
struct Result {
	least_gap: f64,
	crossed: bool,
}

fn play_sequence(
	game: &mut dyn Play,
	wall: &Wall,
	pieces: &[Piece],
	gait: HeldGaitKeys,
) -> Result {
	let mut result = Result {
		least_gap: f64::MAX,
		crossed: false,
	};
	// A sequence that walks round the end of the wall is over for the measure (coming back along the far side is not a crossing), and one
	// that starts on the far side, after the one before walked round, is not measured.
	let mut walked_round = gap(wall, place(game)) < 0.0;
	for (direction, ticks) in pieces {
		for _ in 0..*ticks {
			game.step(PlayInput {
				held: keys_for(direction),
				gait: if direction.is_empty() {
					HeldGaitKeys::default()
				} else {
					gait
				},
				elapsed: TICK,
				camera: CameraFacts::default(),
			});
			let at = place(game);
			let along = if wall.on_x {
				at.1
			} else {
				at.0
			};
			if along < wall.extent.0 || along >= wall.extent.1 {
				walked_round = true;
			}
			if walked_round {
				continue;
			}
			let distance = gap(wall, at);
			result.least_gap = result.least_gap.min(distance);
			result.crossed |= distance < 0.0;
		}
	}
	result
}

/// The sequences: alternating taps of the two neighbours and of the way in with a neighbour at 5, 10 and 20 updates, pressing in and
/// releasing again, and sliding along the wall with small changes of direction.
fn sequences(wall: &Wall) -> Vec<(String, Vec<Piece>)> {
	let [first, second] = wall.neighbours;
	let mut all = Vec::new();
	for every in [5usize, 10, 20] {
		let pairs = 600 / (2 * every);
		all.push((
			format!("taps {first}/{second} every {every}"),
			[(first, every), (second, every)].repeat(pairs),
		));
		all.push((
			format!("taps {}/{first} every {every}", wall.toward),
			[(wall.toward, every), (first, every)].repeat(pairs),
		));
		all.push((
			format!("taps {}/{second} every {every}", wall.toward),
			[(wall.toward, every), (second, every)].repeat(pairs),
		));
	}
	all.push((
		"press in 40, release 30, 20 times".to_owned(),
		[(wall.toward, 40), ("", 30)].repeat(20),
	));
	all.push(("tap in 6, release 6, 40 times".to_owned(), [(wall.toward, 6), ("", 6)].repeat(40)));
	all.push((
		"slide with small changes".to_owned(),
		[(first, 15), (wall.toward, 5), (first, 15), (second, 15), (wall.toward, 5), (second, 15)]
			.repeat(8),
	));
	all.push((
		"slide along, nudge in".to_owned(),
		[(wall.along[0], 20), (wall.toward, 3), (wall.along[1], 20), (wall.toward, 3)].repeat(10),
	));
	all
}

fn wiggle_wall(
	wall: &Wall,
	animated: bool,
	faithful: bool,
) -> Vec<(String, Result)> {
	let Some(mut game) = game_at(wall.start, animated, faithful) else {
		return Vec::new();
	};
	for _ in 0..30 {
		game.step(PlayInput {
			held: HeldDirections::default(),
			gait: HeldGaitKeys::default(),
			elapsed: TICK,
			camera: CameraFacts::default(),
		});
	}
	let mut rows = Vec::new();
	for (gait_name, gait) in [
		("walk", HeldGaitKeys::default()),
		(
			"run",
			HeldGaitKeys {
				run: true,
				..HeldGaitKeys::default()
			},
		),
		(
			"sprint",
			HeldGaitKeys {
				sprint: true,
				..HeldGaitKeys::default()
			},
		),
	] {
		if wall.hoppable && gait_name != "walk" {
			continue;
		}
		for (name, pieces) in sequences(wall) {
			let result = play_sequence(game.as_mut(), wall, &pieces, gait);
			// Back away from the wall so that the next sequence starts in the open.
			play_sequence(
				game.as_mut(),
				wall,
				&[(opposite(wall.toward), 45), ("", 30)],
				HeldGaitKeys::default(),
			);
			rows.push((
				format!(
					"{} {} {gait_name} {name}",
					wall.name,
					if animated {
						"clips"
					} else {
						"lines"
					}
				),
				result,
			));
		}
	}
	rows
}

/// The player never gets through the wall, in the stock's profile (no clearance) or with the wall clearance of the player default
/// profile; with it the player is kept at least 0.3 of a square from the wall's line in every sequence (Q302), without it the least
/// distance is printed (the stock's own is as small: the graze capture `locomotion_graze.lua`).
#[test]
fn wiggling_against_a_wall_never_gets_the_player_through_it() {
	let mut crossings = Vec::new();
	let mut least = [f64::MAX; 2];
	for (index, faithful) in [true, false].into_iter().enumerate() {
		for wall in [&HOUSE_WALL, &START_WALL] {
			for animated in [true, false] {
				for (name, result) in wiggle_wall(wall, animated, faithful) {
					println!(
						"{} {name}: least gap {:.3}{}",
						if faithful {
							"faithful"
						} else {
							"default "
						},
						result.least_gap,
						if result.crossed {
							"  CROSSED"
						} else {
							""
						}
					);
					least[index] = least[index].min(result.least_gap);
					if result.crossed {
						crossings.push(name);
					}
				}
			}
		}
	}
	println!("least gap over all sequences: faithful {:.3}, default {:.3}", least[0], least[1]);
	assert!(crossings.is_empty(), "the player got through the wall in: {crossings:#?}");
	assert!(least[1] >= 0.29, "the wall clearance keeps the player off the wall: {}", least[1]);
}

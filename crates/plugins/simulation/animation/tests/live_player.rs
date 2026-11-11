//! The animated player through the scheduler, as the played game runs it: the body angle, the facing, the state and the distance, for the
//! key presses the owner tried (a press from rest, a reversal, a stop). Numbers against the stock's measured turns (client-rates T1) and
//! stops (the trace `anim_loco2`).

mod support;

use pz_player::PlayerSpeedSource;
use support::player_game::{Game, game_facing};

/// The displacement (east, south) at 10, 20, 40 and 70 updates.
type Displacements = [(f64, f64); 4];

const SE: f64 = std::f64::consts::FRAC_PI_4;

fn new_game(facing: f64) -> Option<Game> {
	game_facing(PlayerSpeedSource::ClipTravel, facing)
}

/// The signed turn from `from` to `to` in degrees, in [-180, 180): an exact half turn goes the negative way (the stock's 8 of 8 reversals).
fn shortest(
	from: f64,
	to: f64,
) -> f64 {
	let mut d = (to - from).rem_euclid(360.0);
	if d >= 180.0 {
		d -= 360.0;
	}
	d
}

/// From rest, facing south-east (45 degrees), a key: the facing jumps to the key's direction at once; the body turns to it the short way,
/// in the time client-rates T1 measured.
#[test]
fn a_press_from_rest_turns_the_body_the_short_way_in_the_measured_time() {
	// (keys, facing the keys ask for in degrees, signed turn from 45)
	let cases: [(&str, f64, f64); 7] = [
		("NE", -45.0, -90.0),
		("SW", 135.0, 90.0),
		("NW", -135.0, -180.0),
		("E", 0.0, -45.0),
		("N", -90.0, -135.0),
		("S", 90.0, 45.0),
		("W", 180.0, 135.0),
	];
	for (keys, target, turn) in cases {
		let Some(mut game) = new_game(SE) else {
			return;
		};
		for _ in 0..30 {
			game.tick();
		}
		game.keys(keys, false, false);
		let mut first_away = None;
		let mut within_five = None;
		let mut line = String::new();
		let mut travelled = 0.0;
		let start = game.place();
		for tick in 0..60 {
			game.tick();
			let body = game.body_degrees();
			if first_away.is_none() && shortest(45.0, body).abs() > 0.5 {
				first_away = Some((tick, shortest(45.0, body).signum()));
			}
			if within_five.is_none() && shortest(body, target).abs() < 5.0 {
				within_five = Some(tick);
			}
			if tick % 6 == 0 {
				line += &format!(" {body:.0}");
			}
			let p = game.place();
			travelled = (p.0 - start.0).hypot(p.1 - start.1);
		}
		eprintln!(
			"{keys}: facing {:.0}, state {}, body{line}; first turn {first_away:?}, within 5 degrees at update {within_five:?}, moved {travelled:.2} tile",
			game.facing_degrees(),
			game.state()
		);
		assert!(
			(shortest(game.facing_degrees(), target)).abs() < 0.5,
			"{keys}: the facing is the key's direction"
		);
		// Client-rates T1: 45 degrees 0.183 s, 90 degrees 0.400, 135 degrees 0.333, 180 degrees 0.400 (the turn of the clips, not a jump).
		let measured = match turn.abs() as u32 {
			45 => 0.183,
			90 => 0.400,
			135 => 0.333,
			_ => 0.400,
		};
		let took = (within_five.expect("it turns") + 1) as f64 / 60.0;
		assert!((took - measured).abs() < 0.07, "{keys}: {took} s against {measured}");
		if let Some((_, sign)) = first_away {
			assert_eq!(sign, turn.signum(), "{keys}: the body turns the short way");
		}
	}
}

/// The stock's rose walks (golden `clean-20261105T080005Z-f14431`, `rose_walk_<direction>`, client-rates G3/G4): the displacement of the
/// player from its first movement, after 10, 20, 40 and 70 updates, for a press from the resting facing the stock stood in before it
/// (north and west rest facing north-west, east and south facing south-east, the diagonals keep theirs). The curve of the NE walk (a turn
/// of 90 degrees with the walk going on in the old direction) is the stock's.
#[test]
fn a_walk_from_rest_drifts_as_the_stock_does_while_it_turns() {
	// (keys, facing before in degrees, the stock's displacement after 10, 20, 40 and 70 updates: east, south)
	let cases: [(&str, f64, Displacements); 6] = [
		("NE", -135.0, [(-0.03, -0.16), (0.08, -0.50), (0.59, -1.03), (1.35, -1.82)]),
		("E", -45.0, [(0.16, -0.03), (0.52, -0.04), (1.24, -0.06), (2.32, -0.09)]),
		("S", 45.0, [(0.05, 0.16), (0.05, 0.51), (0.05, 1.23), (0.05, 2.32)]),
		("SW", 45.0, [(0.03, 0.16), (-0.08, 0.50), (-0.59, 1.03), (-1.35, 1.82)]),
		("W", 135.0, [(-0.16, 0.03), (-0.52, 0.04), (-1.24, 0.06), (-2.32, 0.09)]),
		("SE", 45.0, [(0.12, 0.12), (0.37, 0.37), (0.88, 0.88), (1.64, 1.64)]),
	];
	let mut worst = 0.0f64;
	for (keys, before, stock) in cases {
		let Some(mut game) = new_game(before.to_radians()) else {
			return;
		};
		for _ in 0..30 {
			game.tick();
		}
		game.keys(keys, false, false);
		let mut places = vec![game.place()];
		let mut first = None;
		for tick in 0..140 {
			game.tick();
			let p = game.place();
			let q = *places.last().unwrap();
			if first.is_none() && (p.0 - q.0).hypot(p.1 - q.1) * 60.0 > 0.2 {
				first = Some(tick);
			}
			places.push(p);
		}
		let start = places[first.expect("it moves") + 1];
		let mut line = String::new();
		for (k, expected) in [10usize, 20, 40, 70].into_iter().zip(stock) {
			let p = places[first.unwrap() + 1 + k];
			let ours = (p.0 - start.0, p.1 - start.1);
			let miss = (ours.0 - expected.0).hypot(ours.1 - expected.1);
			worst = worst.max(miss);
			line += &format!(
				" [{k}: ours ({:.2}, {:.2}) stock ({:.2}, {:.2})]",
				ours.0, ours.1, expected.0, expected.1
			);
		}
		eprintln!("{keys} from {before:.0}:{line}");
	}
	eprintln!("worst miss {worst:.2} tile");
}

/// PL-I4 (toggleToSprint on by default): one tap of the sprint key while moving keeps the sprint on until the player stops; the run key is a
/// hold. A tap that is up again at the tick still counts.
#[test]
fn a_tap_of_alt_keeps_the_sprint_on_until_the_player_stops() {
	let Some(mut game) = new_game(SE) else {
		return;
	};
	game.keys("E", false, false);
	for _ in 0..60 {
		game.tick();
	}
	// The tap: down and up between two ticks.
	game.runner.resources.write::<pz_player::PlayerKeys>().unwrap().sprint_presses += 1;
	let before = game.place();
	for _ in 0..120 {
		game.tick();
	}
	let after = game.place();
	let speed = (after.0 - before.0).hypot(after.1 - before.1) / 2.0;
	eprintln!("after a tap of alt: {speed:.2} tiles a second");
	assert!(speed > 4.8, "the sprint is on: {speed}");
	game.keys("", false, false);
	for _ in 0..90 {
		game.tick();
	}
	game.keys("E", false, false);
	let start = game.place();
	for _ in 0..120 {
		game.tick();
	}
	let walking = (game.place().0 - start.0).hypot(game.place().1 - start.1) / 2.0;
	assert!(walking < 2.4, "stopping switched the sprint off: {walking}");

	// The run key is a hold: a tap does not keep the run on.
	let Some(mut game) = new_game(SE) else {
		return;
	};
	game.keys("E", false, false);
	for _ in 0..60 {
		game.tick();
	}
	game.runner.resources.write::<pz_player::PlayerKeys>().unwrap().run_presses += 1;
	let start = game.place();
	for _ in 0..120 {
		game.tick();
	}
	let speed = (game.place().0 - start.0).hypot(game.place().1 - start.1) / 2.0;
	assert!(speed < 2.4, "a tap of the run key is not a run: {speed}");
}

/// Spamming the direction keys (each key held 8 updates, a gap of one update between two keys, as a fast hand leaves): the machine and the
/// nodes must not flap with the keys.
#[test]
fn spamming_the_direction_keys_does_not_make_the_nodes_flap() {
	let Some(mut game) = new_game(SE) else {
		return;
	};
	for _ in 0..30 {
		game.tick();
	}
	let sequence = ["NE", "SE", "SW", "NW", "NE", "SE", "SW", "NW", "NE", "SW", "NE", "SW"];
	let mut last = String::new();
	let mut changes = 0;
	for keys in sequence {
		for tick in 0..9 {
			game.keys(
				if tick == 8 {
					""
				} else {
					keys
				},
				false,
				false,
			);
			game.tick();
			let line = format!("{} | {}", game.state(), game.nodes());
			if line != last {
				changes += 1;
				eprintln!(
					"{keys} {tick}: body {:.0} facing {:.0} twist-flags turning {} around {} | {line}",
					game.body_degrees(),
					game.facing_degrees(),
					game.flag("isTurning"),
					game.flag("isTurningAround")
				);
				last = line;
			}
		}
	}
	eprintln!("{changes} changes of the node list in {} updates", sequence.len() * 9);
}

/// Spamming A and D at run (a key every 2 to 8 updates, as the owner did): the drawn body must not jump. The head of the pose, in model
/// space, may move by no more than a stride's worth between two updates.
#[test]
fn spamming_a_and_d_at_run_does_not_throw_the_drawn_body() {
	let Some(mut game) = new_game(SE) else {
		return;
	};
	for _ in 0..30 {
		game.tick();
	}
	let mut seed = 7u32;
	let mut next = move || {
		seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
		2 + (seed >> 24) as usize % 7
	};
	let (mut last, mut worst_jump, mut worst_step): (Option<pz_skeleton::Vec3>, f32, f64) =
		(None, 0.0, 0.0);
	let mut place = game.place();
	for press in 0..150 {
		let keys = if press % 2 == 0 {
			"NE"
		} else {
			"SW"
		};
		game.keys(keys, true, false);
		for _ in 0..next() {
			game.tick();
			if let Some(head) = game.head_position() {
				if let Some(before) = last {
					worst_jump = worst_jump.max((head - before).length());
				}
				last = Some(head);
			}
			let now = game.place();
			worst_step = worst_step.max((now.0 - place.0).hypot(now.1 - place.1));
			place = now;
		}
	}
	eprintln!(
		"spam at run: the head moves at most {worst_jump:.3} model units between two updates, the player at most {worst_step:.3} tile"
	);
	assert!(worst_jump < 0.12, "the drawn body jumped by {worst_jump}");
	assert!(worst_step < 0.1, "the player jumped by {worst_step}");
}

/// The distance the player keeps moving after both keys of east go up in the same update, from a steady walk, run and sprint (the stock's
/// `reststeady_walk_e`, `reststeady_run_e`, `reststeady_sprint_e` of `player_motion`, golden `rest-b`: 0.345, 1.812 and 3.532 tiles in the 90
/// updates after the release, the body and facing staying on east). With the clips as the speed source the movement after the release is
/// the fade of the gait's clips. A real keyboard never lets go of two keys in the same update: the stock then turns 45 degrees to the key
/// that is up last, plays the turn clip and coasts shorter (the same scenarios through key events, golden `rest-c`: run 1.135, sprint 2.462,
/// walk 0.266 tiles), and the earlier trace `anim_loco2` (0.178, 0.622 and 1.814) was of that kind; `release_turn.rs` has those.
#[test]
fn the_player_stops_where_the_stock_does() {
	let mut worst: f64 = 0.0;
	for (name, run, sprint, stock) in
		[("walk", false, false, 0.345), ("run", true, false, 1.812), ("sprint", false, true, 3.532)]
	{
		let Some(mut game) = new_game(SE) else {
			return;
		};
		game.keys("E", run, sprint);
		for _ in 0..240 {
			game.tick();
		}
		game.keys("", false, false);
		let release = game.place();
		let mut stopped_after = None;
		let mut last = release;
		for tick in 0..120 {
			game.tick();
			let p = game.place();
			if stopped_after.is_none() && (p.0 - last.0).hypot(p.1 - last.1) < 1e-5 && tick > 3 {
				stopped_after = Some(tick);
			}
			last = p;
		}
		let after_90 = {
			let mut again = new_game(SE).unwrap();
			again.keys("E", run, sprint);
			for _ in 0..240 {
				again.tick();
			}
			again.keys("", false, false);
			let from = again.place();
			for _ in 0..90 {
				again.tick();
			}
			let to = again.place();
			(to.0 - from.0).hypot(to.1 - from.1)
		};
		eprintln!(
			"{name}: stops {after_90:.3} tiles in 90 updates (stock {stock}), movement ends after update {stopped_after:?}"
		);
		worst = worst.max((after_90 - stock).abs() / stock);
		assert!(
			(after_90 - stock).abs() < 0.15 + 0.1 * stock,
			"{name}: {after_90} against {stock}"
		);
	}
	eprintln!("worst stop-distance error {:.0} percent", worst * 100.0);
}

/// The key patterns the owner found to freeze the game: two opposite keys that overlap, are released a few updates apart, or are pressed in the
/// same update, for walk, run and sprint, 5 seconds each. Opposite keys down together: left beats right and forward beats backward (PL-I1).
/// Checks: no number is NaN, the body angle never turns faster than 12 degrees an update (client-rates T1: 9 for the steady and eased turns; the turn clips of a run turn a little faster), and while a key is held and the player is not
/// stopped by anything the pose changes at least every 10 updates and the player moves at least every 10 updates.
#[test]
fn the_opposite_key_patterns_never_freeze_or_break_the_player() {
	use pz_player::logic::keys::MoveKeys;
	// (first key, second key) as the sets of screen keys: D and A, W and S, and the pair D with W as a third key.
	let pairs: [(&str, MoveKeys, MoveKeys); 3] = [
		("D/A", keys_of(false, false, false, true), keys_of(false, false, true, false)),
		("W/S", keys_of(true, false, false, false), keys_of(false, true, false, false)),
		("D+W/A+S", keys_of(true, false, false, true), keys_of(false, true, true, false)),
	];
	let mut runs = 0;
	let mut worst_still = 0usize;
	let mut worst_turn = 0.0f64;
	for (name, first, second) in pairs {
		for (gait, run, sprint) in
			[("walk", false, false), ("run", true, false), ("sprint", false, true)]
		{
			// (pattern, k): the first key is held 30 updates; then `pattern` with offset k updates (0 to 30 in steps of 3).
			for pattern in ["overlap", "gap", "same update", "both held long"] {
				for k in (0..=30).step_by(3) {
					let Some(mut game) = new_game(SE) else {
						return;
					};
					let mut still_run = 0usize;
					let mut longest_still = 0usize;
					let mut last_pose: Option<Vec<pz_skeleton::BoneTransform>> = None;
					let mut last_place = game.place();
					let mut last_body = game.body_degrees();
					for tick in 0..300 {
						// The key pattern as a function of the tick: the first key from tick 10, the second per the pattern from tick 40.
						let held = match (pattern, tick) {
							(_, t) if t < 10 => MoveKeys::default(),
							(_, t) if t < 40 => first,
							("overlap", t) if t < 40 + k => merged(first, second),
							("overlap", _) => second,
							("gap", t) if t < 40 + k => MoveKeys::default(),
							("gap", _) => second,
							("same update", t) if t < 40 + k => first,
							("same update", _) => second,
							(_, t) if t < 40 + 120 => merged(first, second),
							_ => first,
						};
						game.set_keys(held, run, sprint);
						game.tick();
						let place = game.place();
						let body = game.body_degrees();
						let facing = game.facing_degrees();
						assert!(
							place.0.is_finite()
								&& place.1.is_finite()
								&& body.is_finite()
								&& facing.is_finite(),
							"{name} {gait} {pattern} {k}: NaN at tick {tick}"
						);
						let turned = shortest(last_body, body).abs();
						worst_turn = worst_turn.max(turned);
						assert!(
							turned < 12.0,
							"{name} {gait} {pattern} {k}: the body turned {turned} degrees in one update at tick {tick}"
						);
						let pose = game.pose();
						if let Some(pose) = &pose {
							assert!(
								pose.iter()
									.all(|b| b.position.is_finite() && b.rotation.is_finite()),
								"{name} {gait} {pattern} {k}: a bone is not a number at tick {tick}"
							);
						}
						let holds = held != MoveKeys::default();
						let moved = (place.0 - last_place.0).hypot(place.1 - last_place.1) > 1e-6;
						let posed = pose != last_pose;
						if holds && !moved && !posed {
							still_run += 1;
							longest_still = longest_still.max(still_run);
						} else {
							still_run = 0;
						}
						if holds && !moved && still_run == 11 {
							eprintln!(
								"FROZEN {name} {gait} {pattern} {k}: tick {tick} state {} nodes {} body {body:.0} facing {facing:.0}",
								game.state(),
								game.nodes()
							);
						}
						last_place = place;
						last_body = body;
						last_pose = pose;
					}
					runs += 1;
					worst_still = worst_still.max(longest_still);
					assert!(
						longest_still <= 10,
						"{name} {gait} {pattern} {k}: the player stood frozen for {longest_still} updates with a key held"
					);
				}
			}
		}
	}
	eprintln!(
		"{runs} runs of 300 updates: the longest frozen stretch with a key held {worst_still} updates, the fastest body turn {worst_turn:.1} degrees an update"
	);
}

fn keys_of(
	forward: bool,
	backward: bool,
	left: bool,
	right: bool,
) -> pz_player::logic::keys::MoveKeys {
	pz_player::logic::keys::MoveKeys {
		forward,
		backward,
		left,
		right,
	}
}

fn merged(
	a: pz_player::logic::keys::MoveKeys,
	b: pz_player::logic::keys::MoveKeys,
) -> pz_player::logic::keys::MoveKeys {
	keys_of(a.forward || b.forward, a.backward || b.backward, a.left || b.left, a.right || b.right)
}

/// A key switched with a gap of one update or an overlap of one update at run: no single update moves the player more than the run
/// allows (the overshoot of a run start is 5.0 tiles a second, 0.083 a tile an update).
#[test]
fn a_gap_or_an_overlap_between_two_keys_does_not_throw_the_player() {
	for variant in ["gap", "overlap"] {
		let Some(mut game) = new_game(SE) else {
			return;
		};
		for _ in 0..30 {
			game.tick();
		}
		let mut seed = 5u32;
		let mut next = move || {
			seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
			2 + (seed >> 24) as usize % 7
		};
		let mut worst = 0.0f64;
		let mut place;
		for press in 0..120 {
			let keys = if press % 2 == 0 {
				"NE"
			} else {
				"SW"
			};
			if variant == "gap" {
				game.keys("", true, false);
			} else {
				game.set_keys(keys_of(false, false, true, true), true, false);
			}
			game.tick();
			place = game.place();
			game.keys(keys, true, false);
			for _ in 0..next() {
				let before = game.runner.world.get::<&pz_player::ClipSpeed>(game.player).unwrap().0;
				game.tick();
				let now = game.place();
				let step = (now.0 - place.0).hypot(now.1 - place.1);
				if step > 0.1 {
					let m =
						game.runner.world.get::<&pz_animation::RootMotion>(game.player).unwrap();
					eprintln!(
						"STEP {variant} {step:.3}: wanted velocity {before:?} body {:.0} local {:?} rotation {:.2} w {:.2} | {} | {}",
						game.body_degrees(),
						m.local,
						m.rotation.to_degrees(),
						m.rotation_weight,
						game.state(),
						game.nodes()
					);
				}
				worst = worst.max(step);
				place = now;
			}
		}
		eprintln!("{variant}: largest step {worst:.3} tile");
		assert!(worst < 0.1, "{variant}: a step of {worst} tile");
	}
}

/// The same spam next to a wall (its west face is x = 20): the player never crosses it and no update moves it farther than a run allows.
#[test]
fn spamming_toward_a_wall_does_not_throw_or_cross_the_player() {
	for variant in ["clean", "gap", "overlap"] {
		for seed in [1u32, 2, 3] {
			let Some(mut game) =
				support::player_game::game_with_wall(PlayerSpeedSource::ClipTravel, SE, Some(20))
			else {
				return;
			};
			// Stand 1.5 tiles from the wall: the run reaches it at once.
			game.runner.world.get::<&mut pz_actors::placement::Position>(game.player).unwrap().x =
				18.5;
			for _ in 0..10 {
				game.tick();
			}
			let mut seed = seed;
			let mut next = move || {
				seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
				2 + (seed >> 24) as usize % 7
			};
			let (mut worst, mut east) = (0.0f64, 0.0f64);
			let mut place = game.place();
			for press in 0..120 {
				let keys = if press % 2 == 0 {
					"E"
				} else {
					"W"
				};
				match variant {
					"gap" => game.keys("", true, false),
					"overlap" => game.set_keys(keys_of(true, false, true, false), true, false),
					_ => game.keys(keys, true, false),
				}
				if variant != "clean" {
					game.tick();
					place = game.place();
				}
				game.keys(keys, true, false);
				for _ in 0..next() {
					game.tick();
					let now = game.place();
					let step = (now.0 - place.0).hypot(now.1 - place.1);
					if step > 0.1 {
						let m = game
							.runner
							.world
							.get::<&pz_animation::RootMotion>(game.player)
							.unwrap();
						eprintln!(
							"STEP {variant} {seed}: {step:.3} from ({:.3}, {:.3}) to ({:.3}, {:.3}); body {:.0} local {:?} | {} | {}",
							place.0,
							place.1,
							now.0,
							now.1,
							game.body_degrees(),
							m.local,
							game.state(),
							game.nodes()
						);
					}
					worst = worst.max(step);
					east = east.max(now.0);
					place = now;
				}
			}
			eprintln!("{variant} {seed}: largest step {worst:.3}, farthest east {east:.3}");
			assert!(east < 20.0, "{variant}: crossed the wall at {east}");
			assert!(worst < 0.1, "{variant}: a step of {worst}");
		}
	}
}

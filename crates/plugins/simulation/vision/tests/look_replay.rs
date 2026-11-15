//! The look rules replayed over the stock's own poses (spec `spec/render/vision.md` V37 a, b, e; V27, V38): the face probe's cases
//! (`tests/oracle/motion/cone_face.lua`, runs `coneface-...`, `conefaceb-...`, `conefacec-...`) give, per update, the animation player's body angle
//! and twist angle (the java agent's trace) and the player's place; the look angle (body plus twist) is the viewer's look and the flags are renewed
//! by the timer of VS1 from the view 5 updates before each renewal. The can-see flags of the 19 by 19 squares round the player that come out are written in the probe's own log format to
//! `.local/engine/cone_series/replay_face/<group>.jsonl` and the cone's axis fitted to them (the fit of `cone_report.py`, `pz_probe_kit::cone_fit`) is compared
//! per update with the axis fitted to the stock's flags of the same update, per group of V37 b. This isolates the rules of this crate from our body
//! angle, which the animation plugin's `tests/torso_twist.rs` and `tests/look_series.rs` run on the whole engine.
//! Skipped, with a message, when the stock runs are not on this machine.

use std::io::Write;

use pz_core::LocalPlayerId;
use pz_core::local_config::repo_root;
use pz_entities::hecs::Entity;
use pz_probe_kit::cone_face::{HALF_BLOCK, StockCase, StockCases, read_all_runs};
use pz_probe_kit::cone_fit::{Flags, axis_of, bearings, half_angle_bracket, wrap};
use pz_vision::ecs::components::view_radius::ViewRadius;
use pz_vision::ecs::components::viewer::Viewer;
use pz_vision::headless::VisionHost;
use pz_vision::{LookInputs, SightField, ViewPoint, ViewerState};
use pz_world::fake::{FlatObject, flat_catalog};
use pz_world::{FlatWorld, SquarePos};
use serde_json::{Value, json};

const FLOOR_SIDE: i32 = 120;
/// Where the replayed player starts on the invented floor, so that the whole walk lies on it.
const FLOOR_START: (f64, f64) = (60.5, 60.5);
/// The fitted axis of ours against the stock's, per case, root mean square in degrees, may be this much more than the stock's own flags are off
/// the stock's own look vector of 6 updates earlier. The stock's flags are not a clean copy of that look vector: they are worked out once every
/// fourth update and are 5 to 8 updates old (VS1), so the stock's own flags are 1.8 to 5.4 degrees off it. The stock's renewals have a phase against
/// the case that is its own (VS1 d); each case is replayed at the four phases a timer of 4 updates has, and the best counts.
const AXIS_BEYOND_STOCK_DEGREES: f64 = 1.5;
/// The half angle the flags bracket (the widest seen and the narrowest unseen angle from the fitted axis, medians over a case): its middle and
/// both ends are within 1 degree of V27's 74.4 degrees at the cone value 144.
const HALF_ANGLE: f64 = 74.4;
const BRACKET_WITHIN_DEGREES: f64 = 1.0;
/// The first updates of a case, whose flags are of the stock's settling.
const SKIP_UPDATES: u64 = 10;
/// How many updates old the stock's flags are on average (VS1 b): the stock's flags of an update are compared with the look of that many updates before.
const SIGHT_LAG: u64 = 6;
/// The phases of a timer of 4 updates (60 updates a second).
const PHASES: usize = 4;

fn floor() -> FlatWorld {
	let mut world = FlatWorld::new(flat_catalog(&[("grass_0", &[], &[])]));
	for y in 0..FLOOR_SIDE {
		for x in 0..FLOOR_SIDE {
			world = world.with_square((x, y, 0), &[FlatObject::plain("grass_0")]);
		}
	}
	world
}

/// The viewer of a replay: a healthy player on foot whose cone has settled.
fn host_with_viewer(first_look: f64) -> (VisionHost, Entity) {
	let mut host = VisionHost::new(floor());
	let state = ViewerState::on_foot(
		LocalPlayerId::FIRST,
		SquarePos::new(FLOOR_START.0 as i32, FLOOR_START.1 as i32, 0),
	);
	let viewer = host.add_looking_viewer(
		state,
		LookInputs {
			look_degrees: first_look,
		},
		ViewRadius(12),
	);
	host.settle_cone(viewer);
	(host, viewer)
}

/// Our 19 by 19 flags in the probe's format: the row-major strings, the square the block is centred on and the place.
struct OurFlags {
	see: String,
	could: String,
	block: (i32, i32),
	place: (f64, f64),
}

fn our_flags(
	host: &VisionHost,
	viewer: Entity,
) -> OurFlags {
	let world = &host.runner.world;
	let place = host.shape_of(viewer).origin;
	let field = world.get::<&SightField>(viewer).expect("flags");
	let (x, y) = (place.x.floor() as i32, place.y.floor() as i32);
	let (mut see, mut could) = (String::new(), String::new());
	for dy in -HALF_BLOCK..=HALF_BLOCK {
		for dx in -HALF_BLOCK..=HALF_BLOCK {
			see.push(if field.can_see(x + dx, y + dy) {
				'1'
			} else {
				'0'
			});
			could.push(if field.could_see(x + dx, y + dy) {
				'1'
			} else {
				'0'
			});
		}
	}
	OurFlags {
		see,
		could,
		block: (x, y),
		place: (place.x, place.y),
	}
}

/// How one case of ours compares with the stock's: the axes root mean square, and the half angle bracket pooled over the case (the medians of the
/// widest seen and the narrowest unseen angle from the fitted axis).
struct Replayed {
	axis_rms: f64,
	/// The stock's own fitted axis against its own Lua look vector of 6 updates earlier: how well the flags follow the look vector at all.
	stock_rms: f64,
	updates: usize,
	widest_seen: f64,
	narrowest_unseen: f64,
}

fn median(mut values: Vec<f64>) -> f64 {
	values.sort_by(|a, b| a.partial_cmp(b).expect("numbers"));
	values.get(values.len() / 2).copied().unwrap_or(f64::NAN)
}

/// The case at each phase of the timer; the phase that comes nearest the stock's flags counts and its rows are written.
fn replay_case(
	tag: &str,
	case: &StockCase,
	out: &mut std::fs::File,
) -> Replayed {
	let mut best: Option<(Replayed, Vec<Value>)> = None;
	for phase in 0..PHASES {
		let (replayed, rows) = replay_case_at_phase(tag, case, phase);
		if best.as_ref().is_none_or(|(kept, _)| replayed.axis_rms < kept.axis_rms) {
			best = Some((replayed, rows));
		}
	}
	let (replayed, rows) = best.expect("a phase");
	for line in rows {
		writeln!(out, "{line}").expect("write");
	}
	for (name, n) in &case.events {
		writeln!(out, "{}", json!({"ev": name, "tag": tag, "n": n})).expect("write");
	}
	replayed
}

fn replay_case_at_phase(
	tag: &str,
	case: &StockCase,
	phase: usize,
) -> (Replayed, Vec<Value>) {
	let first_place = case.updates.values().next().expect("updates").place;
	let shift = (FLOOR_START.0 - first_place.0.floor(), FLOOR_START.1 - first_place.1.floor());
	let first_look = case.updates.values().find_map(|u| u.pose).map_or(0.0, |pose| pose.look());
	let (mut host, viewer) = host_with_viewer(first_look);
	for _ in 0..phase {
		host.step();
	}
	let mut rows = Vec::new();
	let first = case.first_update();
	let (mut sum, mut count) = (0.0, 0usize);
	let mut stock_sum = 0.0;
	let (mut seen_widest, mut unseen_narrowest) = (Vec::new(), Vec::new());
	let mut look = first_look;
	for (&n, update) in &case.updates {
		look = update.pose.map_or(look, |pose| pose.look());
		host.set_look_inputs(
			viewer,
			LookInputs {
				look_degrees: look,
			},
		);
		host.runner.world.get::<&mut Viewer>(viewer).expect("a viewer").0.position = ViewPoint {
			x: update.place.0 + shift.0,
			y: update.place.1 + shift.1,
		};
		host.step();
		let ours = our_flags(&host, viewer);
		rows.push(row(tag, n, &ours, &host, viewer));
		if n < first + SKIP_UPDATES {
			continue;
		}
		let ours_flags = Flags {
			see: &ours.see,
			could: &ours.could,
			block: ours.block,
			place: ours.place,
		};
		// The stock's flags of update n are worked out from the place of 6 updates earlier (V37 e).
		let Some(stock_place) = case.updates.get(&(n - SIGHT_LAG)).map(|earlier| earlier.place)
		else {
			continue;
		};
		let stock_flags = Flags {
			see: &update.see,
			could: &update.could,
			block: update.block,
			place: stock_place,
		};
		let (Some(our_axis), Some(stock_axis)) = (axis_of(&ours_flags), axis_of(&stock_flags))
		else {
			continue;
		};
		let difference = wrap(our_axis - stock_axis);
		sum += difference * difference;
		let stock_difference = case
			.updates
			.get(&(n - SIGHT_LAG))
			.and_then(|earlier| earlier.look)
			.map_or(0.0, |look| wrap(stock_axis - look));
		stock_sum += stock_difference * stock_difference;
		count += 1;
		let (seen, unseen) = half_angle_bracket(&bearings(&ours_flags), our_axis);
		seen_widest.push(seen);
		unseen_narrowest.push(unseen);
	}
	let replayed = Replayed {
		axis_rms: (sum / count.max(1) as f64).sqrt(),
		stock_rms: (stock_sum / count.max(1) as f64).sqrt(),
		updates: count,
		widest_seen: median(seen_widest),
		narrowest_unseen: median(unseen_narrowest),
	};
	(replayed, rows)
}

fn row(
	tag: &str,
	n: u64,
	flags: &OurFlags,
	host: &VisionHost,
	viewer: Entity,
) -> Value {
	let look = host.runner.world.get::<&Viewer>(viewer).expect("a viewer").0.look;
	json!({"ev": "cs", "tag": tag, "n": n, "x": flags.place.0, "y": flags.place.1, "bx": flags.block.0,
		"by": flags.block.1, "see": flags.see, "could": flags.could, "lx": look.x, "ly": look.y})
}

/// Replays the cases of a group and checks each: the axis as near the stock's as the stock's own flags are to its look vector, and the half
/// angle bracket within 1 degree of V27.
fn check_group(
	name: &str,
	cases: &StockCases,
	is_member: impl Fn(&str) -> bool,
) {
	let folder = repo_root().join(".local/engine/cone_series/replay_face");
	std::fs::create_dir_all(&folder).expect("the output folder");
	let mut out = std::fs::File::create(folder.join(format!("{}.jsonl", name.replace(' ', "_"))))
		.expect("the output file");
	let members: Vec<_> = cases.iter().filter(|(tag, _)| is_member(tag)).collect();
	assert!(!members.is_empty(), "{name}: no case");
	for (tag, case) in members {
		let replayed = replay_case(tag, case, &mut out);
		eprintln!(
			"{name:22} {tag:22} {:4} updates, axis {:5.2} rms (the stock's own flags against its look vector: {:5.2}), half angle bracket {:5.2} to {:5.2}",
			replayed.updates,
			replayed.axis_rms,
			replayed.stock_rms,
			replayed.widest_seen,
			replayed.narrowest_unseen
		);
		assert!(
			replayed.axis_rms <= replayed.stock_rms + AXIS_BEYOND_STOCK_DEGREES,
			"{name}, {tag}: the axis is {:.2} degrees rms off the stock's, the stock's own flags are {:.2} off its look vector",
			replayed.axis_rms,
			replayed.stock_rms
		);
		let middle = (replayed.widest_seen + replayed.narrowest_unseen) / 2.0;
		assert!(
			(middle - HALF_ANGLE).abs() <= BRACKET_WITHIN_DEGREES
				&& replayed.widest_seen <= HALF_ANGLE + BRACKET_WITHIN_DEGREES
				&& replayed.narrowest_unseen >= HALF_ANGLE - BRACKET_WITHIN_DEGREES,
			"{name}, {tag}: the half angle is bracketed {:.2} to {:.2}, not within 1 degree of {HALF_ANGLE}",
			replayed.widest_seen,
			replayed.narrowest_unseen
		);
	}
}

fn with_cases(check: impl FnOnce(&StockCases)) {
	if let Some(cases) = read_all_runs() {
		check(&cases);
	}
}

#[test]
fn v37_b_key_turns_walking_running_and_sprinting() {
	with_cases(|cases| {
		check_group("key turns", cases, |tag| {
			tag.starts_with("turn_") && !tag.starts_with("turn_stand")
		})
	});
}

#[test]
fn v37_b_key_turns_from_standing() {
	with_cases(|cases| {
		check_group("key turns from standing", cases, |tag| tag.starts_with("turn_stand"))
	});
}

#[test]
fn v37_b_aim_held_standing_with_the_pointer_in_eight_directions() {
	with_cases(|cases| check_group("aim standing", cases, |tag| tag == "aimseq_stand"));
}

#[test]
fn v37_b_aim_held_strafing_with_walk_or_run_keys() {
	with_cases(|cases| {
		check_group("aim strafing", cases, |tag| tag == "aimseq_walk" || tag == "aimseq_run")
	});
}

#[test]
fn v37_b_the_pointer_moved_round_the_player() {
	with_cases(|cases| check_group("pointer circle", cases, |tag| tag.starts_with("circ_")));
}

#[test]
fn v37_b_the_aim_button_released() {
	with_cases(|cases| {
		check_group("aim released", cases, |tag| {
			tag.starts_with("rel_") || tag.starts_with("relearly_")
		})
	});
}

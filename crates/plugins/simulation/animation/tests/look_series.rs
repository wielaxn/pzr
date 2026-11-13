//! The look angle of the animated player against the stock's, on the key and pointer scripts of the face probe (`tests/oracle/motion/cone_face.lua`,
//! spec `spec/render/vision.md` V37 a, c), and the fatigue series of the cone probe (the cone's width and the near circle at the 11 and the 16 levels).
//!
//! The look angle is the animation's body angle plus its twist angle (`set_look_angle`, written once the twist has stepped); the vision plugin takes
//! it as the viewer's look vector. The face probe's cases are played on our engine (`support/face_script.rs`) and the look vector of every update is
//! compared with the Lua look vector the stock logged. The fatigue test writes the cone probe's series in its log format to
//! `.local/engine/cone_series/` for `tests/oracle/motion/cone_compare.py`.

mod support;

use std::io::Write;
use std::path::PathBuf;

use pz_actors::LocalPlayer;
use pz_actors::placement::Position;
use pz_animation::TorsoTwist;
use pz_core::LocalPlayerId;
use pz_core::local_config::repo_root;
use pz_entities::{App, Plugin, PluginCtx, Query, deps};
use pz_player::{BodyTurn, PlayerSpeedSource, player_movement};
use pz_probe_kit::cone_face::{StockCase, read_all_runs};
use pz_stages::SimStage;
use pz_vision::ecs::components::looking_viewer::looking_viewer_parts;
use pz_vision::ecs::components::view_radius::ViewRadius;
use pz_vision::ecs::components::viewer::Viewer;
use pz_vision::ecs::systems::remember_view_moment::remember_view_moment;
use pz_vision::{
	ConeState, LookInputs, SightField, ViewShape, ViewerState, VisionPlugin, VisionTunables,
};
use pz_world::SquarePos;

use support::face_script::{Rms, play_watched, wrap};
use support::player_game::{Game, game_with_plugins};

const START: (f64, f64) = (40.5, 40.5);
/// The block the stock's sampler logged round the player.
const HALF_BLOCK: i32 = 9;
/// The seconds of the probe's waits are in updates at 60 a second.
const SETTLE_START: usize = 700;
const SETTLE_FATIGUE: usize = 500;
const FATIGUE_SAMPLES: usize = 30;
const FATIGUE_LEVELS: [f64; 11] = [0.0, 0.5, 0.6, 0.65, 0.7, 0.75, 0.8, 0.85, 0.9, 0.95, 1.0];
/// The places inside a square the probe stood at, so that the neighbouring squares' distances take many values.
const CIRCLE_PLACES: [(f64, f64); 9] = [
	(0.5, 0.5),
	(0.9, 0.5),
	(0.1, 0.5),
	(0.5, 0.9),
	(0.5, 0.1),
	(0.9, 0.9),
	(0.1, 0.1),
	(0.75, 0.25),
	(0.25, 0.75),
];
/// Updates the probe waited after a move before it read the flags, and how many it read.
const CIRCLE_SETTLE: usize = 25;
const CIRCLE_SAMPLES: usize = 3;
const CIRCLE_LEVELS: [f64; 16] =
	[0.0, 0.5, 0.6, 0.65, 0.675, 0.7, 0.725, 0.75, 0.775, 0.8, 0.825, 0.85, 0.875, 0.9, 0.95, 1.0];

/// Our look vector against the stock's, per case, root mean square in degrees (V37 a, task of the cone audit: 3 degrees).
const LOOK_WITHIN_DEGREES: f64 = 3.0;
/// A case whose body angle is off by more than this (root mean square) is not held to the look limit: the look is the body angle plus the
/// twist, and the body angle is the player pass's (its turn start and half-turn direction), reported and not tuned.
const BODY_FAULT_DEGREES: f64 = 2.0;

/// Puts the player's place into its viewer before the view is remembered. Only the test writes it: the engine's own bridge from the character to
/// the vision rules is the host's; the look angle itself is written by the animation plugin (`set_look_angle`).
struct PlaceBridge;

impl Plugin for PlaceBridge {
	fn dependencies(&self) -> Vec<pz_entities::PluginKey> {
		deps![VisionPlugin]
	}

	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		ctx.add_system(SimStage::Vision, bridge).before(remember_view_moment);
	}
}

fn bridge(mut players: Query<(&Position, &mut Viewer, &LocalPlayer)>) {
	for (position, viewer, _) in players.iter() {
		viewer.0.position.x = position.x;
		viewer.0.position.y = position.y;
	}
}

fn looking_game(first_look: f64) -> Option<Game> {
	let mut game = game_with_plugins(
		PlayerSpeedSource::ClipTravel,
		std::f64::consts::FRAC_PI_4,
		None,
		|app: &mut App| {
			app.add_plugin(VisionPlugin);
			app.add_plugin(PlaceBridge);
		},
	)?;
	let state = ViewerState::on_foot(
		LocalPlayerId::FIRST,
		SquarePos::new(START.0 as i32, START.1 as i32, 0),
	);
	let tunables = game.runner.resources.read::<VisionTunables>().expect("tunables").clone();
	let inputs = LookInputs {
		look_degrees: first_look,
	};
	let parts = looking_viewer_parts(state, inputs, ViewRadius(12), &tunables);
	game.runner.world.insert(game.player, parts).expect("the player is there");
	Some(game)
}

fn viewer_look_degrees(game: &Game) -> f64 {
	game.runner.world.get::<&Viewer>(game.player).expect("a viewer").0.look.world_degrees()
}

/// The look vector of every update of the stock's cases played on our engine, against the Lua look vector the stock logged for the same update.
#[test]
fn v37_a_the_look_of_the_face_probe_cases_follows_the_stock_look() {
	let Some(cases) = read_all_runs() else {
		return;
	};
	let mut table = Vec::new();
	for (tag, case) in &cases {
		let Some(mut game) = looking_game(0.0) else {
			return;
		};
		let (body, look) = compare_look(&mut game, tag, case);
		table.push((tag.clone(), body.value(), look.value()));
	}
	for (tag, body, look) in &table {
		let note = if *body > BODY_FAULT_DEGREES {
			"  (our body angle is off: reported)"
		} else {
			""
		};
		eprintln!("{tag:24} body {body:6.2} look {look:6.2}{note}");
	}
	let held: Vec<_> = table.iter().filter(|(_, body, _)| *body <= BODY_FAULT_DEGREES).collect();
	assert!(held.len() >= 4, "{} cases are held to the look limit", held.len());
	for (tag, body, look) in held {
		assert!(
			*look <= LOOK_WITHIN_DEGREES,
			"{tag}: the look is {look:.2} degrees rms off the stock's with the body {body:.2} off"
		);
	}
}

/// Plays one case and returns the root mean square of the body angle and of the viewer's look vector against the stock's, over the updates where
/// the stock's pose and look vector are both logged.
fn compare_look(
	game: &mut Game,
	tag: &str,
	case: &StockCase,
) -> (Rms, Rms) {
	let mut ours = Vec::new();
	let poses = play_watched(game, tag, case, |_, game| ours.push(viewer_look_degrees(game)));
	let (mut body, mut look) = (Rms::default(), Rms::default());
	let first = case.first_update();
	for ((n, pose), viewer_look) in poses.iter().zip(&ours) {
		let Some(update) = case.updates.get(n) else {
			continue;
		};
		let (Some(stock_pose), Some(stock_look)) = (update.pose, update.look) else {
			continue;
		};
		if *n < first + support::face_script::SKIP_UPDATES {
			continue;
		}
		body.add(wrap(pose.body - stock_pose.body));
		look.add(wrap(viewer_look - stock_look));
	}
	(body, look)
}

/// V37 c: the head and the shoulders as drawn do not enter the cone. A game whose shoulder twist is thrown about every update (the angle the
/// upper-body bones are turned to) has the same look angle and the same cone axis, update for update.
#[test]
fn v37_c_changing_the_shoulder_pose_does_not_change_the_cone() {
	let (Some(mut calm), Some(mut shaken)) = (looking_game(45.0), looking_game(45.0)) else {
		return;
	};
	for game in [&mut calm, &mut shaken] {
		support::face_script::begin(
			game,
			pz_probe_kit::cone_face::StockPose {
				body: 45.0,
				wanted: 45.0,
				twist: 0.0,
				shoulder_twist: 0.0,
				target_twist: 0.0,
				maximum_twist: 15.0,
				aiming: false,
			},
		);
	}
	for update in 0..120 {
		let keys = if update < 40 {
			""
		} else {
			"SW"
		};
		for game in [&mut calm, &mut shaken] {
			game.keys(keys, false, false);
		}
		let shake = if update % 2 == 0 {
			1.2
		} else {
			-1.2
		};
		shaken.runner.world.get::<&mut TorsoTwist>(shaken.player).expect("a twist").shoulder =
			shake;
		calm.tick();
		shaken.tick();
		assert_eq!(angle_inputs(&calm), angle_inputs(&shaken), "update {update}: the look angle");
		assert_eq!(cone_axis(&calm), cone_axis(&shaken), "update {update}: the cone's axis");
	}
	assert!(angle_inputs(&calm) != 45.0, "the player turned in the test");
}

fn angle_inputs(game: &Game) -> f64 {
	game.runner.world.get::<&LookInputs>(game.player).expect("look inputs").look_degrees
}

fn cone_axis(game: &Game) -> f64 {
	game.runner.world.get::<&ViewShape>(game.player).expect("a shape").axis.world_degrees()
}

struct Run {
	app: Game,
	out: std::fs::File,
	update: usize,
	tag: Option<String>,
}

impl Run {
	fn new(folder: &PathBuf) -> Option<Run> {
		let app = looking_game(45.0)?;
		std::fs::create_dir_all(folder).expect("the output folder");
		let out = std::fs::File::create(folder.join("mod_output.jsonl")).expect("the output file");
		Some(Run {
			app,
			out,
			update: 0,
			tag: None,
		})
	}

	fn log(
		&mut self,
		value: serde_json::Value,
	) {
		writeln!(self.out, "{value}").expect("write the log");
	}

	fn event(
		&mut self,
		name: &str,
		extra: serde_json::Value,
	) {
		let mut value = serde_json::json!({"ev": name, "tag": self.tag, "n": self.update});
		if let (Some(map), Some(more)) = (value.as_object_mut(), extra.as_object()) {
			map.extend(more.clone());
		}
		self.log(value);
	}

	/// One update; while a series is on, the sampler's row.
	fn tick(&mut self) {
		self.app.tick();
		self.update += 1;
		if self.tag.is_some() {
			self.sample();
		}
	}

	fn wait(
		&mut self,
		updates: usize,
	) {
		(0..updates).for_each(|_| self.tick());
	}

	fn sample(&mut self) {
		let world = &self.app.runner.world;
		let position = *world.get::<&Position>(self.app.player).expect("a position");
		let field = world.get::<&SightField>(self.app.player).expect("flags");
		let look = world.get::<&Viewer>(self.app.player).expect("a viewer").0.look;
		let body = world.get::<&BodyTurn>(self.app.player).expect("a body").0.angle.to_degrees();
		let (bx, by) = (position.x.floor() as i32, position.y.floor() as i32);
		let (mut see, mut could) = (String::new(), String::new());
		for dy in -HALF_BLOCK..=HALF_BLOCK {
			for dx in -HALF_BLOCK..=HALF_BLOCK {
				see.push(if field.can_see(bx + dx, by + dy) {
					'1'
				} else {
					'0'
				});
				could.push(if field.could_see(bx + dx, by + dy) {
					'1'
				} else {
					'0'
				});
			}
		}
		drop(field);
		let row = serde_json::json!({"ev": "cs", "tag": self.tag, "n": self.update, "x": position.x, "y": position.y,
			"bx": bx, "by": by, "see": see, "could": could, "lx": look.x, "ly": look.y, "body": body});
		self.log(row);
	}

	fn start_player_at(&mut self) {
		self.teleport(START, std::f64::consts::FRAC_PI_4);
	}

	/// The probe's `tpHold`: the player stands at `at` with the keys up, facing `facing`.
	fn teleport(
		&mut self,
		at: (f64, f64),
		facing: f64,
	) {
		{
			let mut position =
				self.app.runner.world.get::<&mut Position>(self.app.player).expect("a position");
			position.x = at.0;
			position.y = at.1;
		}
		self.app
			.runner
			.world
			.insert(self.app.player, player_movement(facing))
			.expect("the player is there");
		self.app.keys("", false, false);
	}

	/// The probe's fatigue series: the stat held at each level, sampled after the cone settled.
	fn fatigue_series(&mut self) {
		self.start_player_at();
		self.wait(60);
		for fatigue in FATIGUE_LEVELS {
			self.hold_fatigue(fatigue);
			self.wait(SETTLE_FATIGUE);
			self.tag = Some(format!("fat_{fatigue:.2}"));
			self.event("fat", self.fatigue_facts(fatigue));
			self.wait(FATIGUE_SAMPLES);
			self.tag = None;
		}
	}

	/// The probe's circle series (`cone_circle.lua`): per level, two facings and nine places inside the player's square.
	fn circle_series(&mut self) {
		for fatigue in CIRCLE_LEVELS {
			self.hold_fatigue(fatigue);
			self.event("fat", self.fatigue_facts(fatigue));
			self.wait(SETTLE_FATIGUE);
			for (name, facing) in [("S", std::f64::consts::FRAC_PI_2), ("E", 0.0)] {
				for (number, offset) in CIRCLE_PLACES.iter().enumerate() {
					let at = (START.0.floor() + offset.0, START.1.floor() + offset.1);
					self.teleport(at, facing);
					self.wait(CIRCLE_SETTLE);
					self.tag = Some(format!("circ_{fatigue:.3}_{name}_{}", number + 1));
					self.wait(CIRCLE_SAMPLES);
					self.tag = None;
				}
			}
		}
	}

	fn hold_fatigue(
		&mut self,
		fatigue: f64,
	) {
		let mut viewer =
			self.app.runner.world.get::<&mut Viewer>(self.app.player).expect("a viewer");
		viewer.0.tiredness = fatigue;
	}

	/// What the stock logged beside a level: the effective fatigue and the detection range before it.
	fn fatigue_facts(
		&self,
		fatigue: f64,
	) -> serde_json::Value {
		let tunables = self.app.runner.resources.read::<VisionTunables>().expect("tunables");
		let effective = pz_vision::effective_fatigue(fatigue, &tunables.circle);
		let viewer = self.app.runner.world.get::<&Viewer>(self.app.player).expect("a viewer");
		let radius = pz_vision::near_circle_radius(&viewer.0, &tunables.circle);
		serde_json::json!({"fatigue": fatigue, "effective": effective, "radius": radius})
	}
}

fn output_folder(name: &str) -> PathBuf {
	repo_root().join(".local/engine/cone_series").join(name)
}

#[test]
fn the_fatigue_series_of_the_cone_probe_run_on_our_engine() {
	let Some(mut run) = Run::new(&output_folder("fatigue")) else {
		return;
	};
	run.start_player_at();
	run.wait(SETTLE_START);
	run.fatigue_series();
	run.circle_series();
	let cone = *run.app.runner.world.get::<&ConeState>(run.app.player).expect("a cone");
	assert!(cone.degrees() > 0.0);
}

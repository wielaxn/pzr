//! The local player of a game and the simulation it lives in: the keys of the frame go in, the updates the frame ran are stepped, and
//! the place, facing and body the picture draws come out. A single-player game and a connected one play the player the same way; they
//! differ in the world around it and in who is told where it stands.

use pz_actors::placement::{Facing, Position};
use pz_animation::{AnimationPose, ClipStore};
use pz_entities::hecs::Entity;
use pz_entities::{Runner, Stepping};
use pz_player::logic::keys::MoveKeys;
use pz_player::{
	Aiming, BodyTurn, Locomotion, PlayerAim, PlayerControls, PlayerKeys, SmoothStop, WallClearance,
};
use pz_render_shared::character_model::{BodyPose, Skeleton};
use pz_render_shared::ecs::resources::played_body::PlayedBody;
use pz_render_shared::projection::FollowedPosition;
use pz_render_window::logic::engine_settings::player_rules;
use pz_render_window::logic::interpolation::{LastTwoFacings, LastTwoUpdates};
use pz_render_window::play::CameraFacts;

use crate::args::ClientRun;
use crate::ecs::resources::position_samples::PositionSamples;
use crate::play::position_log::{PositionLog, header_for_run};
use crate::play::spawn_player::{START_FACING, spawn_player};
use crate::play::{PlayInput, PlayedPlace};

/// Whole ticks one frame may run to catch up; the rest of a long stall is dropped.
const MAX_CATCH_UP: u32 = 5;

/// The player and the app it is simulated in.
pub struct PlayedPlayer {
	pub runner: Runner,
	player: Entity,
	/// Where the player stood after the last two updates: the picture draws it between them.
	places: LastTwoUpdates,
	/// Which way the player faced after the last two updates.
	facings: LastTwoFacings,
	/// Which way the player's body pointed after the last two updates: the body angle lags the facing while it turns (PL-T6), and the 3D
	/// body is drawn at the body angle.
	bodies: LastTwoFacings,
	/// How far into the next update the last frame was: the facing the picture draws is blended with it.
	blend: f64,
	/// The clip store's skeleton, copied once for the poses handed to the renderer.
	skeleton: Option<std::sync::Arc<Skeleton>>,
	/// The log of the player's positions, when the run asked for one.
	position_log: Option<PositionLog>,
}

/// How the player moved in the last frame, for whoever tells others about it.
#[derive(Debug, Clone, Copy)]
pub struct PlayerMotion {
	pub at: FollowedPosition,
	pub facing: f64,
	/// A move direction is held (the player may be pushing at a wall).
	pub moving: bool,
	/// How fast the gait's curve moves the player now, in squares a second.
	pub speed: f64,
	pub running: bool,
	pub sprinting: bool,
	/// The walk speed and walk injury variables of the body.
	pub walk_variable: f32,
	pub walk_injury: f32,
}

impl PlayedPlayer {
	/// Puts the player at `at` in the app, with the rules of the run (wall clearance, the sneak key), the fixed update rate and the
	/// position log the run asked for.
	pub fn start(
		mut runner: Runner,
		run: &ClientRun,
		at: FollowedPosition,
		tick_rate: f64,
	) -> Result<PlayedPlayer, String> {
		// pzr:ext Q302 the wall clearance of the player's rules (on in the player default and clean, off in faithful) is given to the player plugin
		let rules = player_rules(&run.window)?;
		*runner.resources.write::<WallClearance>().expect("the player plugin's clearance") =
			WallClearance(rules.wall_clearance);
		// pzr:ext Q310 whether a player that lets go of every key while its body still turns glides to a stop (on in the player default and clean, off in faithful)
		*runner.resources.write::<SmoothStop>().expect("the player plugin's smooth stop") =
			SmoothStop(rules.smooth_stop);
		// the sneak key acts as the engine setting says (a toggle unless changed); the run and sprint keys follow the stock's options
		*runner.resources.write::<PlayerControls>().expect("the player plugin's controls") =
			rules.controls;
		runner.set_stepping(Stepping::Fixed {
			tick_rate,
			max_catch_up: MAX_CATCH_UP,
		});
		let player = spawn_player(&mut runner, at, &run.window.install);
		let position_log = open_position_log(run, tick_rate, at)?;
		Ok(PlayedPlayer {
			runner,
			player,
			places: LastTwoUpdates::standing_at(at),
			facings: LastTwoFacings::standing_at(START_FACING),
			bodies: LastTwoFacings::standing_at(START_FACING),
			blend: 0.0,
			skeleton: None,
			position_log,
		})
	}

	/// Gives the player the keys of the frame, runs the updates the frame's time asks for, and returns what the picture draws.
	pub fn step(
		&mut self,
		input: &PlayInput,
	) -> Option<PlayedPlace> {
		self.press(input);
		let frame = self.runner.run_frame(input.elapsed);
		self.keep_skeleton();
		let now = self.at()?;
		self.places.after_updates(now, frame.ticks_run);
		self.facings.after_updates(self.facing()?, frame.ticks_run);
		self.bodies.after_updates(self.body_angle()?, frame.ticks_run);
		let shown = PlayedPlace {
			places: self.places,
			facings: self.facings,
			blend: frame.alpha,
		};
		self.blend = frame.alpha;
		self.log_frame(&shown, input.camera);
		Some(shown)
	}

	fn press(
		&mut self,
		input: &PlayInput,
	) {
		let Some(mut keys) = self.runner.resources.write::<PlayerKeys>() else {
			return;
		};
		keys.moves = MoveKeys {
			forward: input.held.up,
			backward: input.held.down,
			left: input.held.left,
			right: input.held.right,
		};
		keys.sneak = input.gait.sneak;
		keys.run = input.gait.run;
		keys.sprint = input.gait.sprint;
		keys.run_presses += u32::from(input.gait.run_pressed);
		keys.sprint_presses += u32::from(input.gait.sprint_pressed);
		keys.sneak_presses += u32::from(input.gait.sneak_pressed);
		drop(keys);
		self.aim(input);
	}

	/// Gives the player the aim input the camera sampled and the world point under the mouse (one sample, shared with the pan).
	fn aim(
		&mut self,
		input: &PlayInput,
	) {
		if let Some(mut aim) = self.runner.resources.write::<PlayerAim>() {
			*aim = PlayerAim {
				held: input.camera.aiming,
				point: input.camera.aim_point,
				// the hands are a later slice of the player plugin
				armed: false,
			};
		}
	}

	/// The body the 3D pass draws: the pose the animation plugin gave the player and the angle it points at.
	pub fn played_body(&self) -> PlayedBody {
		PlayedBody {
			pose: self.pose(),
			angle: Some(self.bodies.blended(self.blend) as f32),
			aiming: self.aiming(),
			..PlayedBody::default()
		}
	}

	/// The player aims after the last update.
	fn aiming(&self) -> bool {
		self.runner.world.get::<&Aiming>(self.player).is_ok_and(|aiming| aiming.0)
	}

	/// Where the player stands after the last update.
	pub fn at(&self) -> Option<FollowedPosition> {
		let position = self.runner.world.get::<&Position>(self.player).ok()?;
		Some(FollowedPosition {
			x: position.x,
			y: position.y,
			level: f64::from(position.level),
		})
	}

	/// How the player stands and moves after the last update.
	pub fn motion(&self) -> Option<PlayerMotion> {
		let locomotion = *self.runner.world.get::<&Locomotion>(self.player).ok()?;
		let variables = self
			.runner
			.world
			.get::<&pz_player::AdjustedVariables>(self.player)
			.map(|adjusted| adjusted.0)
			.unwrap_or_default();
		Some(PlayerMotion {
			at: self.at()?,
			facing: self.facing()?,
			moving: locomotion.gait.is_some(),
			speed: locomotion.motion.speed,
			running: locomotion.gait == Some(pz_player::Gait::Run),
			sprinting: locomotion.gait == Some(pz_player::Gait::Sprint),
			walk_variable: variables.walk,
			walk_injury: variables.walk_injury,
		})
	}

	/// Ticks the simulation has run.
	pub fn ticks(&self) -> u64 {
		self.runner.ticks()
	}

	/// Ends the position log in order.
	pub fn finish(&mut self) {
		if let Some(log) = self.position_log.as_mut() {
			log.finish();
		}
	}

	/// The way the player faces now: the forward direction the keys set at once (spec player-locomotion PL-T6), which the cut-away and the
	/// field of view read.
	fn facing(&self) -> Option<f64> {
		self.runner.world.get::<&Facing>(self.player).ok().map(|facing| facing.0)
	}

	/// The angle the player's body points at after the last update: it turns towards the facing, the short way.
	fn body_angle(&self) -> Option<f64> {
		self.runner.world.get::<&BodyTurn>(self.player).ok().map(|body| body.0.angle)
	}

	/// The pose the animation plugin gave the player after the last update, on the clip store's skeleton; `None` without animation (the bind pose).
	fn pose(&self) -> Option<BodyPose> {
		let pose = self.runner.world.get::<&AnimationPose>(self.player).ok()?;
		let local = pose.0.as_ref()?;
		let skeleton = self.skeleton.clone()?;
		Some(BodyPose {
			skeleton,
			local: std::sync::Arc::from(&**local),
		})
	}

	/// Copies the clip store's skeleton once, when there is one.
	fn keep_skeleton(&mut self) {
		if self.skeleton.is_none() {
			let store = self.runner.resources.read::<ClipStore>();
			self.skeleton =
				store.and_then(|store| store.skeleton().cloned()).map(std::sync::Arc::new);
		}
	}

	/// Writes the updates this frame ran into the position log, with the place its picture draws the player at.
	fn log_frame(
		&mut self,
		shown: &PlayedPlace,
		camera: CameraFacts,
	) {
		let Some(log) = self.position_log.as_mut() else {
			return;
		};
		let Some(mut samples) = self.runner.resources.write::<PositionSamples>() else {
			return;
		};
		let drawn = shown.shown();
		log.record_frame(
			&mut samples.waiting,
			([drawn.x, drawn.y, drawn.level], shown.shown_facing()),
			camera,
		);
	}
}

/// Opens the position log the run asked for, with the header of the run.
fn open_position_log(
	run: &ClientRun,
	tick_rate: f64,
	at: FollowedPosition,
) -> Result<Option<PositionLog>, String> {
	let Some(request) = run.position_log.as_ref() else {
		return Ok(None);
	};
	let start_place = (at.x, at.y, at.level as i32);
	let header = header_for_run(run, tick_rate, start_place);
	PositionLog::create(&request.path, header).map(Some)
}

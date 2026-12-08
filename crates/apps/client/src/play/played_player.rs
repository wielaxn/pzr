//! The local player of a game and the simulation it lives in: the keys of the frame go in, the updates the frame ran are stepped, and
//! the place, facing and body the picture draws come out. A single-player game and a connected one play the player the same way; they
//! differ in the world around it and in who is told where it stands.

use pz_actors::placement::{Facing, Position};
use pz_animation::logic::rules::{AIM_ARMS_THROUGH_TAPS, idle_blend_variant_from};
use pz_animation::{AnimationPose, AnimationVariables, ClipStore, DrawnPose, IdleBlendVariant};
use pz_core::LocalPlayerId;
use pz_entities::hecs::{Entity, World};
use pz_entities::{Runner, Stepping};
use pz_lua_api::{GameLink, GameSpeed};
use pz_player::logic::keys::MoveKeys;
use pz_player::logic::shortest_angle;
use pz_player::logic::turning::BodyAngle;
use pz_player::{
	Aiming, BodyTurn, Height, Locomotion, PlayerAim, PlayerControls, PlayerKeys, SmoothStop,
	WallClearance,
};
use pz_render_shared::character_model::{BodyPose, Skeleton};
use pz_render_shared::ecs::resources::played_body::PlayedBody;
use pz_render_shared::projection::FollowedPosition;
use pz_render_shared::types::flagged_view::FlaggedView;
use pz_render_window::logic::engine_settings::{client_settings, player_rules};
use pz_render_window::logic::interpolation::{LastTwoFacings, LastTwoUpdates};
use pz_render_window::logic::last_two_poses::LastTwoPoses;
use pz_render_window::play::CameraFacts;
use pz_vision::ecs::resources::player_looks::PlayerLooks;
use pz_world::{SharedTerrain, Terrain};

use crate::args::ClientRun;
use crate::ecs::resources::bone_samples::BoneSamples;
use crate::ecs::resources::flag_samples::FlagSamples;
use crate::ecs::resources::position_samples::PositionSamples;
use crate::play::bone_log::BoneLog;
use crate::play::drawn_pose_trace::DrawnPoseTrace;
use crate::play::flag_log::FlagLog;
use crate::play::position_log::{PositionLog, header_for_run};
use crate::play::spawn_player::{START_FACING, give_played_body, spawn_default_player};
use crate::play::{PlayInput, PlayedPlace};

/// The animation flags that say an arm is busy, so the hand on that side draws nothing (held-items HI8 step 1).
const HIDE_RIGHT_HAND_FLAG: &str = "hideEquippedHandR";
const HIDE_LEFT_HAND_FLAG: &str = "hideEquippedHandL";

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
	/// Which way the player looked (the vision rules' look: the body angle plus the twist) after the last two updates: the vision polygon is cast along it,
	/// blended by the same fraction as the place. Unused (the view's facing) while the player has no viewer.
	looks: LastTwoFacings,
	/// The pose of the player's bones after the last two updates: the 3D body is drawn between them by the same fraction as the place.
	poses: LastTwoPoses,
	/// How far the pose drawn this frame is from the one of the frame before, for the frame trace; kept only when the run asked for a trace.
	drawn_pose: Option<DrawnPoseTrace>,
	/// How far into the next update the last frame was: the facing the picture draws is blended with it.
	blend: f64,
	/// The clip store's skeleton, copied once for the poses handed to the renderer.
	skeleton: Option<std::sync::Arc<Skeleton>>,
	/// The log of the player's positions, when the run asked for one.
	position_log: Option<PositionLog>,
	/// The log or dump of the player's bones, when the run asked for one.
	bone_log: Option<BoneLog>,
	/// The log of the flags of the played character's view, when the run asked for one.
	flag_log: Option<FlagLog>,
	/// The speed the game screen's speed control holds, for a game that has one: the updates run at its factor and not at all while it is paused. None:
	/// the updates run at the plain rate.
	pub speed: Option<GameSpeed>,
	/// The game's hold on the Lua, for a game made from the creation screens: its world (the entities and items the Lua holds) is in the Lua's host between
	/// the updates and in `runner` while one runs. None: the world is always in `runner`.
	link: Option<GameLink>,
	/// Whether the game's world is in `runner` now.
	world_here: bool,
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
	/// Puts the default player at `at` in the app, with the rules of the run (wall clearance, the sneak key), the fixed update rate and the
	/// position log the run asked for.
	pub fn start(
		runner: Runner,
		run: &ClientRun,
		at: FollowedPosition,
		tick_rate: f64,
	) -> Result<PlayedPlayer, String> {
		PlayedPlayer::start_as(runner, run, at, tick_rate, None)
	}

	/// [`PlayedPlayer::start`] for a game with a Lua: the played body is the character the creation screens made, the entity the Lua holds in the world it
	/// made, which this game now steps. `None` plays the default character.
	pub fn start_as(
		mut runner: Runner,
		run: &ClientRun,
		at: FollowedPosition,
		tick_rate: f64,
		game: Option<GameLink>,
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
		// pzr:ext D312 the idle blend's variant is pinned when the run's settings say so (an app with the animation plugin holds the resource)
		if let Some(mut variant) = runner.resources.write::<IdleBlendVariant>() {
			*variant = idle_blend_variant_from(&client_settings(&run.window)?.numbers);
		}
		runner.set_stepping(Stepping::Fixed {
			tick_rate,
			max_catch_up: MAX_CATCH_UP,
		});
		// pzr:fix Q339 faithful.render.cosmetic.aim-arms-through-taps the drawn arms of a held aim keep the aim pose through taps of a movement key; on in the player default and clean, off in faithful
		let drawn_pose =
			client_settings(&run.window)?.switches.value(AIM_ARMS_THROUGH_TAPS).unwrap_or(false);
		let player = match &game {
			Some(link) => take_up_character(&mut runner, link, at, drawn_pose)?,
			None => spawn_default_player(&mut runner, at, &run.window.install, drawn_pose),
		};
		let position_log = open_position_log(run, tick_rate, at)?;
		let bone_log =
			run.bones.as_ref().map(|request| BoneLog::create(request, tick_rate)).transpose()?;
		let flag_log =
			run.flags.as_ref().map(|request| FlagLog::create(request, tick_rate)).transpose()?;
		Ok(PlayedPlayer {
			runner,
			player,
			places: LastTwoUpdates::standing_at(at),
			facings: LastTwoFacings::standing_at(START_FACING),
			bodies: LastTwoFacings::standing_at(START_FACING),
			looks: LastTwoFacings::standing_at(START_FACING),
			poses: LastTwoPoses::default(),
			drawn_pose: run.window.frame_trace.is_some().then(DrawnPoseTrace::default),
			blend: 0.0,
			skeleton: None,
			position_log,
			bone_log,
			flag_log,
			speed: None,
			world_here: game.is_none(),
			link: game,
		})
	}

	/// Turns the standing player to face `angle` (radians, east 0, south a quarter turn) before the first update: the facing is the angle itself,
	/// the body is the same direction in single precision wrapped into minus pi up to but not including pi (a body facing west is minus pi),
	/// and the pictures drawn from here on start from it, so nothing turns at the first update.
	pub fn face_at_start(
		&mut self,
		angle: f64,
	) {
		let body = f64::from(shortest_angle::closest(0.0, angle as f32));
		let player = self.player;
		let turned = (Facing(angle), BodyTurn(BodyAngle::facing(body)));
		let _ = self.runner.world.insert(player, turned);
		self.facings = LastTwoFacings::standing_at(angle);
		self.bodies = LastTwoFacings::standing_at(body);
		self.looks = LastTwoFacings::standing_at(angle);
	}

	/// The speed the game's speed control holds, for a game that has one.
	pub fn game_speed(&self) -> Option<GameSpeed> {
		self.link.as_ref().map(GameLink::speed)
	}

	/// Runs `work` with the game's world in `runner` (the Lua's host holds it between the updates). A game with no Lua has it there always.
	pub fn in_game_world<R>(
		&mut self,
		work: impl FnOnce(&mut PlayedPlayer) -> R,
	) -> R {
		let entered = !self.world_here
			&& self.link.as_ref().is_some_and(|link| link.exchange_world(&mut self.runner));
		self.world_here |= entered;
		let answer = work(self);
		if entered {
			self.world_here = false;
			if let Some(link) = &self.link {
				link.exchange_world(&mut self.runner);
			}
		}
		answer
	}

	/// Reads the game's world wherever it is now: in `runner` while an update runs, in the Lua's host between the updates.
	fn read_world<R>(
		&self,
		read: impl FnOnce(&World) -> R,
	) -> Option<R> {
		if self.world_here {
			return Some(read(&self.runner.world));
		}
		self.link.as_ref()?.read_world(|world, _| read(world))
	}

	/// The link of a game that has a Lua, for the speed and the character's dress.
	pub fn link(&self) -> Option<&GameLink> {
		self.link.as_ref()
	}

	/// Gives the player the keys of the frame, runs the updates the frame's time asks for, and returns what the picture draws.
	pub fn step(
		&mut self,
		input: &PlayInput,
	) -> Option<PlayedPlace> {
		self.in_game_world(|me| me.step_in_world(input))
	}

	fn step_in_world(
		&mut self,
		input: &PlayInput,
	) -> Option<PlayedPlace> {
		self.press(input);
		let frame = match self.speed {
			Some(speed) => pz_session::run_frame(&mut self.runner, input.elapsed, speed),
			None => self.runner.run_frame(input.elapsed),
		};
		self.keep_skeleton();
		let now = self.drawn_at()?;
		self.places.after_updates(now, frame.ticks_run);
		self.facings.after_updates(self.facing()?, frame.ticks_run);
		self.bodies.after_updates(self.body_angle()?, frame.ticks_run);
		if let Some(look) = self.look_angle() {
			self.looks.after_updates(look, frame.ticks_run);
		}
		self.poses.after_updates(self.pose_after_update(), frame.ticks_run);
		let shown = PlayedPlace {
			places: self.places,
			facings: self.facings,
			blend: frame.alpha,
			flagged: self.flagged_view(),
		};
		self.blend = frame.alpha;
		self.trace_drawn_pose();
		self.log_frame(&shown, input.camera);
		Some(shown)
	}

	/// Notes the pose this frame draws for the frame trace.
	fn trace_drawn_pose(&mut self) {
		let drawn = self.poses.blended(self.blend);
		if let Some(trace) = self.drawn_pose.as_mut() {
			trace.after_frame(drawn);
		}
	}

	/// The frame trace's note for the last frame: how far the drawn pose moved.
	pub fn trace_note(&self) -> Option<String> {
		self.drawn_pose.as_ref()?.note()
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
		keys.interact = input.gait.interact;
		keys.interact_shift = input.gait.interact_shift;
		keys.attack_held = input.camera.attack_held;
		keys.shove_presses += u32::from(input.gait.shove_pressed);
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
			// pzr:dev D236 the bones are the blend of the last two updates' poses by the fraction the place uses
			pose: self.poses.blended(self.blend),
			angle: Some(self.bodies.blended(self.blend) as f32),
			view_axis: self.view_axis(),
			aiming: self.aiming(),
			..PlayedBody::default()
		}
	}

	/// The way the player looks after the last update, in radians (east 0, south a quarter turn): the vision rules' look vector of the update, published
	/// once the update's flags are worked out. `None` while the player has no viewer.
	fn look_angle(&self) -> Option<f64> {
		let looks = self.runner.resources.read::<PlayerLooks>()?;
		let look = looks.of(LocalPlayerId::FIRST)?.look;
		Some(look.y.atan2(look.x))
	}

	/// The unit vector the vision polygon is cast along this frame, the look of the last two updates blended; `None` while the player has no viewer.
	fn view_axis(&self) -> Option<(f64, f64)> {
		self.look_angle()?;
		let angle = self.looks.blended(self.blend);
		Some((angle.cos(), angle.sin()))
	}

	/// The view the player's flags were last worked out from: what the vision rules' timer renewed from, for the picture to light and cut from. `None` while
	/// the player has no viewer.
	fn flagged_view(&self) -> Option<FlaggedView> {
		let looks = self.runner.resources.read::<PlayerLooks>()?;
		let moment = looks.of(LocalPlayerId::FIRST)?.flagged;
		Some(FlaggedView {
			position: (moment.position.x, moment.position.y),
			axis: (moment.axis.x, moment.axis.y),
			cone_degrees: moment.cone_degrees,
		})
	}

	/// The hands whose animation holds the hide flag now, right and left (held-items HI8 step 1: the arm is busy and the hand draws nothing).
	pub fn hands_hidden_by_animation(&self) -> [bool; 2] {
		let player = self.player;
		self.read_world(|world| {
			world.get::<&AnimationVariables>(player).map_or([false; 2], |variables| {
				[variables.flag(HIDE_RIGHT_HAND_FLAG), variables.flag(HIDE_LEFT_HAND_FLAG)]
			})
		})
		.unwrap_or([false; 2])
	}

	/// The player aims after the last update.
	fn aiming(&self) -> bool {
		let player = self.player;
		self.read_world(|world| world.get::<&Aiming>(player).is_ok_and(|aiming| aiming.0))
			.unwrap_or(false)
	}

	/// Where the player stands after the last update.
	pub fn at(&self) -> Option<FollowedPosition> {
		let player = self.player;
		self.read_world(|world| {
			let position = world.get::<&Position>(player).ok()?;
			Some(FollowedPosition {
				x: position.x,
				y: position.y,
				level: f64::from(position.level),
			})
		})?
	}

	/// Where the picture draws the player after the last update: [`PlayedPlayer::at`] with the height above the level, which a stairs lifts it
	/// by and a fall carries it down by, so that the camera and the body follow the height.
	pub fn drawn_at(&self) -> Option<FollowedPosition> {
		let player = self.player;
		let at = self.at()?;
		let above_level = self
			.read_world(|world| world.get::<&Height>(player).map(|height| height.above_level).ok())?
			.unwrap_or(0.0);
		Some(FollowedPosition {
			level: at.level + above_level,
			..at
		})
	}

	/// How the player stands and moves after the last update.
	pub fn motion(&self) -> Option<PlayerMotion> {
		let player = self.player;
		let (locomotion, variables) = self.read_world(|world| {
			let locomotion = *world.get::<&Locomotion>(player).ok()?;
			let variables = world
				.get::<&pz_player::AdjustedVariables>(player)
				.map(|adjusted| adjusted.0)
				.unwrap_or_default();
			Some((locomotion, variables))
		})??;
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

	/// The world the simulation holds, for a window that draws it: the same world, not a copy.
	pub fn shared_world(&self) -> Option<SharedTerrain> {
		self.runner.resources.read::<Terrain>().map(|terrain| terrain.shared())
	}

	/// The player's entity.
	pub fn player(&self) -> Entity {
		self.player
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
		if let Some(log) = self.flag_log.as_mut() {
			log.finish();
		}
	}

	/// The way the player faces now: the forward direction the keys set at once (spec player-locomotion PL-T6), which the cut-away and the
	/// field of view read.
	fn facing(&self) -> Option<f64> {
		let player = self.player;
		self.read_world(|world| world.get::<&Facing>(player).ok().map(|facing| facing.0))?
	}

	/// The angle the player's body points at after the last update: it turns towards the facing, the short way.
	fn body_angle(&self) -> Option<f64> {
		let player = self.player;
		self.read_world(|world| world.get::<&BodyTurn>(player).ok().map(|body| body.0.angle))?
	}

	/// The pose the player is drawn in after the last update, on the clip store's skeleton: the drawn pose when the player has one (Q339), else the
	/// pose the animation plugin made; `None` without animation (the bind pose).
	fn pose_after_update(&self) -> Option<BodyPose> {
		let player = self.player;
		let skeleton = self.skeleton.clone()?;
		self.read_world(|world| {
			let drawn = world.get::<&DrawnPose>(player).ok();
			let simulated = world.get::<&AnimationPose>(player).ok();
			let local = match (&drawn, &simulated) {
				(Some(drawn), _) => drawn.pose.as_ref()?,
				(None, Some(simulated)) => simulated.0.as_ref()?,
				(None, None) => return None,
			};
			Some(BodyPose {
				skeleton,
				local: std::sync::Arc::from(&**local),
			})
		})?
	}

	/// Copies the clip store's skeleton once, when there is one.
	fn keep_skeleton(&mut self) {
		if self.skeleton.is_none() {
			let store = self.runner.resources.read::<ClipStore>();
			self.skeleton =
				store.and_then(|store| store.skeleton().cloned()).map(std::sync::Arc::new);
		}
	}

	/// Writes the updates this frame ran into the position log and the bone log, with the place its picture draws the player at.
	fn log_frame(
		&mut self,
		shown: &PlayedPlace,
		camera: CameraFacts,
	) {
		self.log_positions(shown, camera);
		self.log_bones();
		self.log_flags();
	}

	fn log_positions(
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

	fn log_flags(&mut self) {
		let Some(log) = self.flag_log.as_mut() else {
			return;
		};
		if let Some(mut samples) = self.runner.resources.write::<FlagSamples>() {
			log.record_frame(&mut samples);
		}
	}

	fn log_bones(&mut self) {
		let Some(log) = self.bone_log.as_mut() else {
			return;
		};
		if let Some(mut samples) = self.runner.resources.write::<BoneSamples>() {
			log.record_frame(&mut samples);
		}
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

/// Makes the character the Lua holds the played body: it gets the parts a played body moves with, in the world the Lua made.
fn take_up_character(
	runner: &mut Runner,
	link: &GameLink,
	at: FollowedPosition,
	with_drawn_pose: bool,
) -> Result<Entity, String> {
	let player = link.local_player().ok_or("the Lua has no local player to play")?;
	if !link.exchange_world(runner) {
		return Err("the Lua's world is in use".to_owned());
	}
	give_played_body(runner, player, at, with_drawn_pose);
	link.exchange_world(runner);
	Ok(player)
}

//! The zombies a tester puts in a debug game as targets: a file the tester drops asks for zombies near the player, for hits by numbers, or for the zombies to
//! go; the zombies the simulation holds are listed for the window to draw.
//!
//! Only a game started with `-debug` has this (the game's zombie plugins and the testbed are added to its session then, `ClientGame::start`).

use std::path::PathBuf;
use std::sync::Arc;

use pz_actors::{LocalPlayer, ZombieKind};
use pz_actors::placement::{Facing, Position};
use pz_animation::{AnimationPose, ClipStore};
use pz_entities::Resources;
use pz_entities::hecs::{Entity, World};
use pz_lua_api::LuaHost;
use pz_render_shared::character_model::{BodyPose, BodySex, Skeleton};
use pz_render_shared::projection::FollowedPosition;
use pz_render_shared::types::other_body::OtherBody;
use pz_zombie_testbed::{DebugHit, PlacementRequest, ZombiePlacements, ZombieSkin};
use pz_vision::SightField;
use pz_zombies::FightReports;
use pz_zombies::logic::population::ZombieLook;

use crate::play::body_visibility;
use crate::play::zombie_commands::{PlaceSpec, Target, ZombieCommand, parse_commands};
use crate::play::zombie_look::ZombieDresser;

/// The environment variable that names the file a tester drops to give the zombies a command (`zombie_commands`).
// pzr:ext D1511 a tester gives a debug game commands (place a zombie, hit it by numbers, take them away) by dropping the file named by PZR_GAME_ZOMBIE_FILE; the original has no such hook (its debug horde tools are Lua windows)
pub const ZOMBIE_COMMAND_VARIABLE: &str = "PZR_GAME_ZOMBIE_FILE";

/// What a debug game holds to place, hit and show zombies.
pub struct ZombieTargets {
	file: Option<PathBuf>,
	dresser: Option<ZombieDresser>,
	/// The clip store's skeleton, copied once for the poses handed to the renderer.
	skeleton: Option<Arc<Skeleton>>,
}

impl ZombieTargets {
	/// The targets of a game whose Lua is `lua`: the file the environment names, and what dresses a zombie (without it, the zombies are drawn as plain bodies
	/// with a warning).
	pub fn new(
		lua: &LuaHost,
		install: &std::path::Path,
	) -> ZombieTargets {
		let dresser = ZombieDresser::new(lua, install)
			.map_err(|why| eprintln!("WARNING: the zombies are not dressed: {why}"))
			.ok();
		ZombieTargets {
			file: std::env::var_os(ZOMBIE_COMMAND_VARIABLE).map(PathBuf::from),
			dresser,
			skeleton: None,
		}
	}

	/// Carries out the commands of the file when the tester dropped one (the file is taken away): zombies are asked for near `player_at`, hits are posted by
	/// `player` and zombies are asked to go; the simulation does each in its next update.
	pub fn serve_commands(
		&mut self,
		resources: &Resources,
		player: Entity,
		player_at: Option<FollowedPosition>,
	) {
		let Some(file) = self.file.as_ref().filter(|file| file.is_file()) else {
			return;
		};
		let text = std::fs::read_to_string(file).unwrap_or_default();
		let _ = std::fs::remove_file(file);
		self.run_commands(&text, resources, player, player_at);
	}

	/// Carries out the commands of `text` (the lines of the file; see `zombie_commands`).
	pub fn run_commands(
		&mut self,
		text: &str,
		resources: &Resources,
		player: Entity,
		player_at: Option<FollowedPosition>,
	) {
		let (commands, problems) = parse_commands(text);
		for problem in problems {
			eprintln!("WARNING: zombie command: {problem}");
		}
		for command in commands {
			apply(resources, player, player_at, command);
		}
	}

	// pzr:dev D1514 each zombie is listed at the place and in the pose of the game's last update, with no blend between updates (the played body is blended)
	/// The zombies the game holds that a tester placed, as the window draws them: where each stands, its look and the pose of its last update.
	pub fn bodies(
		&mut self,
		resources: &Resources,
		world: &World,
	) -> Vec<OtherBody> {
		if self.skeleton.is_none() {
			let store = resources.read::<ClipStore>();
			self.skeleton = store.and_then(|store| store.skeleton().cloned()).map(Arc::new);
		}
		let mut query = world.query::<(
			&ZombieKind,
			&Position,
			&Facing,
			&ZombieLook,
			&ZombieSkin,
			Option<&AnimationPose>,
		)>();
		let mut viewers = world.query::<(&SightField, &Position, &LocalPlayer)>();
		let viewer = viewers.iter().next().map(|(field, position, _)| (field, (position.x, position.y)));
		let mut bodies = Vec::new();
		for (_, position, facing, look, skin, pose) in query.iter() {
			let shown_to_the_player = viewer.is_none_or(|(field, at)| {
				body_visibility::is_shown(field, at, (position.x, position.y, position.level))
			});
			if !shown_to_the_player {
				continue;
			}
			let sex = if look.female {
				BodySex::Female
			} else {
				BodySex::Male
			};
			let dressed = self.dresser.as_mut().and_then(|dresser| {
				dresser.look(&look.outfit.0, look.female, &skin.texture_name(look.female))
			});
			bodies.push(OtherBody {
				place: FollowedPosition {
					x: position.x,
					y: position.y,
					level: f64::from(position.level),
				},
				angle: facing.0 as f32,
				sex,
				look: dressed,
				pose: self.pose_of(pose),
			});
		}
		bodies
	}

	fn pose_of(
		&self,
		pose: Option<&AnimationPose>,
	) -> Option<BodyPose> {
		let local = pose?.0.as_ref()?;
		Some(BodyPose {
			skeleton: self.skeleton.clone()?,
			local: Arc::from(&**local),
		})
	}
}

fn apply(
	resources: &Resources,
	player: Entity,
	player_at: Option<FollowedPosition>,
	command: ZombieCommand,
) {
	match command {
		ZombieCommand::Place(spec) => place(resources, player_at, &spec),
		ZombieCommand::Hit {
			target,
			damage_number,
			knocks_down,
		} => hit(
			resources,
			player,
			target,
			DebugHit {
				damage_number,
				knocks_down,
			},
		),
		ZombieCommand::Clear => {
			if let Some(mut placements) = resources.write::<ZombiePlacements>() {
				placements.request_removal_of_all();
			}
		}
	}
}

fn place(
	resources: &Resources,
	player_at: Option<FollowedPosition>,
	spec: &PlaceSpec,
) {
	let (Some(at), Some(mut placements)) = (player_at, resources.write::<ZombiePlacements>())
	else {
		return;
	};
	let (dx, dy) = spec.offset;
	let position = Position {
		x: at.x + dx,
		y: at.y + dy,
		level: at.level.floor() as i32,
	};
	let facing = match spec.facing_degrees {
		Some(degrees) => Facing(degrees.to_radians()),
		None => Facing::along(-dx, -dy),
	};
	let mut request = PlacementRequest::new(position, facing, &spec.outfit);
	request.female = spec.female;
	request.health = spec.health;
	request.skin_index = spec.skin;
	request.rot_stage = spec.rot_stage;
	request.speed = spec.speed;
	request.active = spec.active;
	request.attacks = spec.attacks;
	placements.request(request);
}

fn hit(
	resources: &Resources,
	player: Entity,
	target: Target,
	debug_hit: DebugHit,
) {
	let (Some(placements), Some(mut reports)) =
		(resources.read::<ZombiePlacements>(), resources.write::<FightReports>())
	else {
		return;
	};
	let placed = placements.placed();
	let chosen: Vec<Entity> = match target {
		Target::All => placed.to_vec(),
		Target::Last => placed.last().copied().into_iter().collect(),
		Target::Index(index) => placed.get(index).copied().into_iter().collect(),
	};
	for zombie in chosen {
		reports.post_hit(debug_hit.report(zombie, player));
	}
}

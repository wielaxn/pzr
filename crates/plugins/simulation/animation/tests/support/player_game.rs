//! A scheduled game with the animated local player on a flat floor, for the tests that walk it with keys.

#![allow(dead_code)]

use pz_actors::logic::movement::Movement;
use pz_actors::placement::Position;
use pz_actors::{ActorsPlugin, CharacterSpec, LocalPlayer, SimOptions, new_character};
use pz_animation::logic::player_variables::player_defaults;
use pz_animation::{
	ActorAnimationPlugin, AnimationLibrary, AnimationPlugin, animation_bundle, person_twist,
};
use pz_climate::WorldClock;
use pz_core::local_config::oracle_install;
use pz_entities::hecs::Entity;
use pz_entities::{App, Runner, Stepping};
use pz_items::ItemsPlugin;
use pz_items::environment::ItemEnvironment;
use pz_items::inventory::ItemStore;
use pz_items::quirks::Quirks;
use pz_player::logic::gait::Gait;
use pz_player::logic::keys::MoveKeys;
use pz_player::logic::speed::{SpeedInputs, steady_speed};
use pz_player::{PlayerKeys, PlayerPlugin, PlayerSpeedSource, player_movement};
use pz_stages::SimStage;
use pz_time::{SimMode, UpdatePacing};
use pz_world::fake::{FlatObject, flat_catalog};
use pz_world::{FlatWorld, Terrain, WorldPlugin};

const SIDE: i32 = 80;

pub fn floor() -> FlatWorld {
	floor_with_wall(None)
}

/// The floor with a wall along the west face of column `wall_x` (a wall that blocks the way east), when given.
pub fn floor_with_wall(wall_x: Option<i32>) -> FlatWorld {
	let mut world = FlatWorld::new(flat_catalog(&[
		("floor_0", &["solidfloor"], &[]),
		("wall_w_0", &["collideW", "cutW"], &["WallW"]),
	]));
	for y in 0..SIDE {
		for x in 0..SIDE {
			let mut objects = vec![FlatObject::plain("floor_0")];
			if wall_x == Some(x) {
				objects.push(FlatObject::plain("wall_w_0"));
			}
			world = world.with_square((x, y, 0), &objects);
		}
	}
	world
}

pub struct Game {
	pub runner: Runner,
	pub player: Entity,
}

pub fn game(source: PlayerSpeedSource) -> Option<Game> {
	game_facing(source, 0.0)
}

/// A game whose player stands facing `facing` radians (east 0, south a quarter turn).
pub fn game_facing(
	source: PlayerSpeedSource,
	facing: f64,
) -> Option<Game> {
	game_with_wall(source, facing, None)
}

/// A game with a wall along the west face of column `wall_x`.
pub fn game_with_wall(
	source: PlayerSpeedSource,
	facing: f64,
	wall_x: Option<i32>,
) -> Option<Game> {
	game_with_plugins(source, facing, wall_x, |_| {})
}

/// A game with more plugins added after the animation's (`extra`).
pub fn game_with_plugins(
	source: PlayerSpeedSource,
	facing: f64,
	wall_x: Option<i32>,
	extra: impl FnOnce(&mut App),
) -> Option<Game> {
	game_in_world(source, facing, floor_with_wall(wall_x), extra)
}

/// A game in a world of your own, with more plugins added after the animation's (`extra`).
pub fn game_in_world(
	source: PlayerSpeedSource,
	facing: f64,
	world: FlatWorld,
	extra: impl FnOnce(&mut App),
) -> Option<Game> {
	game_in_terrain(source, facing, Terrain::new(world), extra)
}

/// A game over any terrain (the real map of the install, for instance).
pub fn game_in_terrain(
	source: PlayerSpeedSource,
	facing: f64,
	terrain: Terrain,
	extra: impl FnOnce(&mut App),
) -> Option<Game> {
	let install = oracle_install().ok()?;
	let media = install.join("media");
	if !media.join("anims_X").is_dir() {
		eprintln!("skipped: no install");
		return None;
	}
	let library = pz_animation::install::load_animation_library(&media, &["player"]).ok()?;
	let clips = pz_animation::install::load_clip_store(&media, &["Bob"], 4).ok()?;
	let options = SimOptions::default();
	let mut app = App::new(&SimStage::ALL);
	app.resources.insert(
		WorldClock::at_age(0.0, options.day_length_minutes).expect("a positive day length"),
	);
	app.resources.insert(UpdatePacing::new(SimMode::Solo, SimMode::Solo.tick_rate()));
	app.resources.insert(options);
	app.resources.insert(library);
	app.resources.insert(clips);
	app.resources.insert(source);
	app.add_plugin(ItemsPlugin::new(Quirks::default(), Default::default()));
	app.add_plugin(ActorsPlugin);
	app.add_plugin(WorldPlugin::with_terrain(terrain));
	app.add_plugin(PlayerPlugin);
	app.add_plugin(ActorAnimationPlugin);
	app.add_plugin(AnimationPlugin);
	extra(&mut app);
	let mut runner = app.finish().expect("the plugins plan");
	runner.set_stepping(Stepping::Fixed {
		tick_rate: 60.0,
		max_catch_up: 5,
	});
	let bundle = {
		let mut items = runner.resources.write::<ItemStore>().expect("the item store");
		new_character(&mut items, CharacterSpec::default())
	};
	let player = runner.world.spawn(bundle);
	runner
		.world
		.insert(
			player,
			(
				Position {
					x: 10.5,
					y: 10.5,
					level: 0,
				},
				LocalPlayer,
			),
		)
		.expect("made");
	runner.world.insert(player, player_movement(facing)).expect("made");
	let animation = {
		let library = runner.resources.read::<AnimationLibrary>().expect("the library");
		animation_bundle(&library, "player", player_defaults()).expect("the player kind")
	};
	runner.world.insert(player, animation).expect("made");
	runner.world.insert(player, person_twist()).expect("made");
	if let Ok(scripts) = ItemEnvironment::load_install(&install) {
		let inventory =
			runner.world.get::<&pz_actors::Inventory>(player).expect("an inventory").container;
		let mut items = runner.resources.write::<ItemStore>().expect("the item store");
		if let Ok(shoes) = scripts.make_item(&mut items, "Base.Shoes_Black") {
			items.wear_at(inventory, pz_actors::logic::movement::gear::SHOES_LOCATION, shoes);
		}
	}
	Some(Game {
		runner,
		player,
	})
}

impl Game {
	pub fn hold(
		&mut self,
		run: bool,
		sprint: bool,
	) {
		let mut keys = self.runner.resources.write::<PlayerKeys>().expect("the keys");
		keys.moves = MoveKeys {
			forward: false,
			backward: true,
			left: false,
			right: true,
		};
		keys.run = run;
		keys.sprint = sprint;
	}

	/// Walks east for `seconds` after a settling time and returns the speed over the last second.
	pub fn speed_after(
		&mut self,
		seconds: usize,
	) -> f64 {
		let mut last = None;
		let mut start = (0.0, 0.0);
		for tick in 0..seconds * 60 {
			self.runner.tick();
			if tick + 60 == seconds * 60 {
				start = self.place();
			}
			last = Some(self.place());
		}
		let end = last.expect("ticks ran");
		(end.0 - start.0).hypot(end.1 - start.1)
	}

	pub fn place(&self) -> (f64, f64) {
		let position = self.runner.world.get::<&Position>(self.player).expect("a position");
		(position.x, position.y)
	}

	pub fn fitted(
		&self,
		gait: Gait,
	) -> f64 {
		let movement = self.runner.world.get::<&Movement>(self.player).expect("movement");
		steady_speed(&SpeedInputs {
			gait,
			sneaking: false,
			walk_variable: f64::from(movement.variables.walk),
			run_variable: f64::from(movement.variables.run),
			walk_injury: 0.0,
		})
	}
}

impl Game {
	/// Holds the keys of a compass direction (`E`, `SE`, ... as the oracle names them; `""` for none) and the gait keys.
	pub fn keys(
		&mut self,
		compass: &str,
		run: bool,
		sprint: bool,
	) {
		let (forward, backward, left, right) = match compass {
			"N" => (true, false, false, true),
			"NE" => (false, false, false, true),
			"E" => (false, true, false, true),
			"SE" => (false, true, false, false),
			"S" => (false, true, true, false),
			"SW" => (false, false, true, false),
			"W" => (true, false, true, false),
			"NW" => (true, false, false, false),
			_ => (false, false, false, false),
		};
		let mut keys = self.runner.resources.write::<PlayerKeys>().expect("the keys");
		keys.moves = MoveKeys {
			forward,
			backward,
			left,
			right,
		};
		keys.run = run;
		keys.sprint = sprint;
	}

	pub fn tick(&mut self) {
		self.runner.tick();
	}

	/// The body angle of the player, in degrees (east 0, south 90).
	pub fn body_degrees(&self) -> f64 {
		self.runner
			.world
			.get::<&pz_player::BodyTurn>(self.player)
			.expect("a body")
			.0
			.angle
			.to_degrees()
	}

	pub fn facing_degrees(&self) -> f64 {
		self.runner
			.world
			.get::<&pz_actors::placement::Facing>(self.player)
			.expect("a facing")
			.0
			.to_degrees()
	}

	pub fn state(&self) -> String {
		self.runner
			.world
			.get::<&pz_animation::ActionMachine>(self.player)
			.expect("a machine")
			.0
			.current
			.clone()
	}
}

impl Game {
	/// The live nodes of the player's animator as `layer:name(weight)` (a leaving node is marked `-`).
	pub fn nodes(&self) -> String {
		let animator =
			self.runner.world.get::<&pz_animation::Animator>(self.player).expect("an animator");
		let mut parts = Vec::new();
		for (index, layer) in animator.layers.iter().enumerate() {
			for live in &layer.nodes {
				parts.push(format!(
					"{index}:{}{}({:.2})",
					if live.leaving {
						"-"
					} else {
						""
					},
					live.name,
					live.weight()
				));
			}
		}
		parts.join(" ")
	}

	pub fn flag(
		&self,
		name: &str,
	) -> bool {
		self.runner
			.world
			.get::<&pz_animation::AnimationVariables>(self.player)
			.expect("variables")
			.flag(name)
	}
}

impl Game {
	/// Where the head of the drawn body is in model space (the model's origin is the player's place; the body angle turns the model), or
	/// `None` before the first pose.
	pub fn head_position(&self) -> Option<pz_skeleton::Vec3> {
		let clips = self.runner.resources.read::<pz_animation::ClipStore>()?;
		let skeleton = clips.skeleton()?;
		let pose = self.runner.world.get::<&pz_animation::AnimationPose>(self.player).ok()?;
		let local = pose.0.as_ref()?;
		let mut models = vec![pz_skeleton::Mat4::IDENTITY; skeleton.len()];
		skeleton.model_transforms(local, &mut models);
		Some(models[skeleton.index_of("Bip01_Head")?].w_axis.truncate())
	}
}

impl Game {
	/// Holds exactly these screen keys and the gait keys.
	pub fn set_keys(
		&mut self,
		moves: MoveKeys,
		run: bool,
		sprint: bool,
	) {
		let mut keys = self.runner.resources.write::<PlayerKeys>().expect("the keys");
		keys.moves = moves;
		keys.run = run;
		keys.sprint = sprint;
	}

	/// The local bone transforms of the pose after the last update.
	pub fn pose(&self) -> Option<Vec<pz_skeleton::BoneTransform>> {
		let pose = self.runner.world.get::<&pz_animation::AnimationPose>(self.player).ok()?;
		pose.0.as_ref().map(|pose| pose.to_vec())
	}
}

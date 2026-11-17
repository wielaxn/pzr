//! A small world and an app with the player plugin, for the tests that walk the player through the scheduler.

#![allow(dead_code)]

use pz_actors::logic::movement::gear::SHOES_LOCATION;
use pz_actors::logic::movement::Movement;
use pz_actors::placement::Position;
use pz_actors::{new_character, ActorsPlugin, CharacterSpec, LocalPlayer, SimOptions};
use pz_climate::WorldClock;
use pz_core::local_config::oracle_install;
use pz_entities::hecs::Entity;
use pz_entities::{App, Runner, Stepping};
use pz_items::environment::ItemEnvironment;
use pz_items::inventory::ItemStore;
use pz_items::quirks::Quirks;
use pz_items::ItemsPlugin;
use pz_player::logic::keys::MoveKeys;
use pz_player::{player_movement, PathFollowPlugin, PlayerKeys, PlayerPlugin, WallClearance};
use pz_stages::SimStage;
use pz_time::{SimMode, UpdatePacing};
use pz_world::fake::{flat_catalog, FlatObject};
use pz_world::{FlatWorld, Terrain, WorldPlugin};

/// The side of the square floor the tests build, in squares.
pub const FLOOR_SIDE: i32 = 60;

/// The tiles of the test world: a floor, walls on the north and west edges, a tall solid crate and a shut door on the north edge.
pub fn catalog() -> pz_world::tiles::TileCatalog {
	flat_catalog(&[
		("floor_0", &["solidfloor"], &[]),
		("wall_n_0", &["collideN", "cutN"], &["WallN"]),
		("wall_w_0", &["collideW", "cutW"], &["WallW"]),
		("door_n_0", &["collideN", "doorN"], &[]),
		("crate_0", &["solid"], &[]),
	])
}

/// A floor of `FLOOR_SIDE` squares each way with the extra objects the test names.
pub fn floor_with(extra: &[((i32, i32), FlatObject)]) -> FlatWorld {
	let mut world = FlatWorld::new(catalog());
	for y in 0..FLOOR_SIDE {
		for x in 0..FLOOR_SIDE {
			let mut objects = vec![FlatObject::plain("floor_0")];
			objects.extend(
				extra.iter().filter(|(at, _)| *at == (x, y)).map(|(_, object)| object.clone()),
			);
			world = world.with_square((x, y, 0), &objects);
		}
	}
	world
}

/// A wall along the west face of column `x`, from row `first` to row `last`.
pub fn west_wall(
	x: i32,
	first: i32,
	last: i32,
) -> Vec<((i32, i32), FlatObject)> {
	(first..=last).map(|y| ((x, y), FlatObject::plain("wall_w_0"))).collect()
}

/// The app: the actors and player plugins over a world, one local player standing at `start` facing south-east.
pub struct PlayerApp {
	pub runner: Runner,
	pub player: Entity,
	/// The player wears shoes (the install's item scripts were there to make them), so its variables are the stock's neutral ones.
	pub shod: bool,
}

impl PlayerApp {
	pub fn new(
		world: FlatWorld,
		start: (f64, f64),
	) -> PlayerApp {
		PlayerApp::over(Terrain::new(world), start)
	}

	/// The app over any terrain (the real map of the install, for instance).
	pub fn over(
		terrain: Terrain,
		start: (f64, f64),
	) -> PlayerApp {
		PlayerApp::made(terrain, start, false)
	}

	/// The app with the path service and the player's path follower, over a hand-built world.
	pub fn walking(
		world: FlatWorld,
		start: (f64, f64),
	) -> PlayerApp {
		PlayerApp::made(Terrain::new(world), start, true)
	}

	fn made(
		terrain: Terrain,
		start: (f64, f64),
		path_follow: bool,
	) -> PlayerApp {
		let options = SimOptions::default();
		let mut app = App::new(&SimStage::ALL);
		app.resources.insert(
			WorldClock::at_age(0.0, options.day_length_minutes).expect("a positive day length"),
		);
		app.resources.insert(UpdatePacing::new(SimMode::Solo, SimMode::Solo.tick_rate()));
		app.resources.insert(options);
		app.add_plugin(ItemsPlugin::new(Quirks::default(), Default::default()));
		app.add_plugin(ActorsPlugin);
		app.add_plugin(WorldPlugin::with_terrain(terrain));
		app.add_plugin(PlayerPlugin);
		if path_follow {
			app.add_plugin(PathFollowPlugin);
		}
		let mut runner = app.finish().expect("the plugins plan");
		let bundle = {
			let mut items = runner.resources.write::<ItemStore>().expect("the item store");
			new_character(&mut items, CharacterSpec::default())
		};
		let player = runner.world.spawn(bundle);
		let place = Position {
			x: start.0,
			y: start.1,
			level: 0,
		};
		runner.world.insert(player, (place, LocalPlayer)).expect("the player was made");
		runner.world.insert(player, player_movement(std::f64::consts::FRAC_PI_4)).expect("made");
		let mut app = PlayerApp {
			runner,
			player,
			shod: false,
		};
		app.put_on_shoes();
		app
	}

	/// Puts black shoes on the player when the install's item scripts are on this machine. The neutral variables of the oracle (walk 0.8,
	/// run 0.65) are those of a shod player.
	fn put_on_shoes(&mut self) {
		let Ok(install) = oracle_install() else {
			return;
		};
		let Ok(scripts) = ItemEnvironment::load_install(&install) else {
			return;
		};
		let inventory = self
			.runner
			.world
			.get::<&pz_actors::Inventory>(self.player)
			.expect("an inventory")
			.container;
		let mut items = self.runner.resources.write::<ItemStore>().expect("the item store");
		let Ok(shoes) = scripts.make_item(&mut items, "Base.Shoes_Black") else {
			return;
		};
		items.wear_at(inventory, SHOES_LOCATION, shoes);
		self.shod = true;
	}

	/// The walk and run variables the last tick set.
	pub fn variables(&self) -> (f64, f64) {
		let movement = self.runner.world.get::<&Movement>(self.player).expect("movement");
		(f64::from(movement.variables.walk), f64::from(movement.variables.run))
	}

	/// Puts the player at `at`, standing and facing `facing`, with the keys up.
	pub fn teleport(
		&mut self,
		at: (f64, f64),
		facing: f64,
	) {
		{
			let mut position =
				self.runner.world.get::<&mut Position>(self.player).expect("a position");
			position.x = at.0;
			position.y = at.1;
			// A walk may have ended on another level, up a stairs or down a fall.
			position.level = 0;
		}
		self.runner
			.world
			.insert(self.player, player_movement(facing))
			.expect("the player is there");
		self.hold(MoveKeys::default(), false, false);
	}

	/// Keeps the player at least `clearance` squares from the line of a wall (the extra of Q302; nothing is the original's).
	pub fn with_clearance(
		mut self,
		clearance: f64,
	) -> PlayerApp {
		self.set_clearance(clearance);
		self
	}

	/// Sets the clearance from now on.
	pub fn set_clearance(
		&mut self,
		clearance: f64,
	) {
		*self.runner.resources.write::<WallClearance>().expect("the clearance") =
			WallClearance(clearance);
	}

	/// Ticks `rate` times a second from now on.
	pub fn at_rate(
		mut self,
		rate: f64,
	) -> PlayerApp {
		self.runner.set_stepping(Stepping::Fixed {
			tick_rate: rate,
			max_catch_up: 5,
		});
		self
	}

	/// Holds these keys from now on.
	pub fn hold(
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

	/// Presses the sneak key once.
	pub fn press_sneak(&mut self) {
		self.runner.resources.write::<PlayerKeys>().expect("the keys").sneak_presses += 1;
	}

	pub fn tick(&mut self) {
		self.runner.tick();
	}

	/// The level the player stands on.
	pub fn level(&self) -> i32 {
		self.runner.world.get::<&Position>(self.player).expect("a position").level
	}

	pub fn place(&self) -> (f64, f64) {
		let position = self.runner.world.get::<&Position>(self.player).expect("a position");
		(position.x, position.y)
	}
}

/// The keys for one of the eight world directions, named by compass point as the oracle names them (north is W+D, east S+D, south S+A,
/// west W+A, and the four diagonals are single keys).
pub fn compass(name: &str) -> MoveKeys {
	let (forward, backward, left, right) = match name {
		"N" => (true, false, false, true),
		"NE" => (false, false, false, true),
		"E" => (false, true, false, true),
		"SE" => (false, true, false, false),
		"S" => (false, true, true, false),
		"SW" => (false, false, true, false),
		"W" => (true, false, true, false),
		"NW" => (true, false, false, false),
		other => panic!("no direction {other}"),
	};
	MoveKeys {
		forward,
		backward,
		left,
		right,
	}
}

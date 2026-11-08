//! The scene: an app with every simulation plugin over the real map, three players in the town and a crowd of zombies.

use pz_actors::ecs::components::character::new_character;
use pz_actors::placement::{Facing, Position};
use pz_actors::{ActorsPlugin, CharacterSpec, SimTunables};
use pz_audio::{AudioPlugin, LocalListener};
use pz_climate::ClimatePlugin;
use pz_core::local_config::{oracle_install, repo_root};
use pz_core::seed::GOLDEN_SEED_TEXT;
use pz_core::{LocalPlayerId, WorldRng};
use pz_entities::hecs::Entity;
use pz_entities::{App, PlanError, Runner};
use pz_items::ItemsPlugin;
use pz_items::inventory::ItemStore;
use pz_items::quirks::Quirks;
use pz_nav::NavPlugin;
use pz_stages::{SimStage, WorldSeedNumber};
use pz_time::{SimMode, TimePlugin};
use pz_vision::VisionPlugin;
use pz_vision::ecs::components::player_square::PlayerSquare;
use pz_vision::ecs::components::view_radius::ViewRadius;
use pz_vision::ecs::components::viewer::spawn_viewer;
use pz_vision::logic::server::ServerSight;
use pz_vision::logic::tunables::VisionTunables;
use pz_vision::logic::viewer::ViewerState;
use pz_world::WorldLoad;
use pz_world::zombie_map::{CHUNK_SQUARES, IntensityMask, IntensityTable, MapIntensity};
use pz_world::{
	ErosionSetup, SquareArea, SquarePos, Terrain, WorldBuilder, WorldMap, WorldPlugin, WorldRecipe,
};
use pz_zombies::logic::population::PopulationOptions;
use pz_zombies::{Population, ZombieLore, ZombieTunables, ZombiesPlugin, new_zombie};

use crate::variation::Variation;

/// The seed of the world's random streams.
pub const SCENE_SEED: u64 = 0x5EED_0001;
/// Where the three players start: the shop front of the town the navigation tests walk in, and two places along the main road.
pub const PLAYER_STARTS: [(i32, i32); 3] = [(10613, 9444), (10660, 9470), (10570, 9420)];
/// Squares each way from a player that the world must have loaded.
pub const LOADED_MARGIN: i32 = 28;
/// How many chunks each way from the start the stored zombie intensity is read for (the players walk less far than this).
const INTENSITY_REACH_CHUNKS: i32 = 14;
/// Zombies placed by hand around each player at the start, on top of what the population makes.
const HORDE_PER_PLAYER: usize = 90;
/// Every this many of the horde's zombies notices its player at once, so that route requests come in bursts.
const NOTICE_EVERY: usize = 3;
/// The ring around a player the horde stands on, in squares from the player.
const HORDE_RING: (f64, f64) = (8.0, 24.0);
/// How many doors the script opens and closes.
pub const SCRIPTED_DOORS: usize = 4;
/// How far from the first player the script looks for doors.
const DOOR_SEARCH_MARGIN: i32 = 40;

/// A door of the real map: its square and its place in the square's objects.
#[derive(Debug, Clone, Copy)]
pub struct DoorSpot {
	pub square: SquarePos,
	pub index: usize,
}

/// What the script needs to know about the scene it drives.
pub struct Cast {
	/// The characters, in the order of `PLAYER_STARTS`.
	pub players: Vec<Entity>,
	/// The viewers of the local players.
	pub viewers: Vec<Entity>,
	/// The server's block of each player.
	pub blocks: Vec<Entity>,
	/// The zombies placed by hand, in the order they were made.
	pub horde: Vec<Entity>,
	/// Doors found near the first player.
	pub doors: Vec<DoorSpot>,
}

/// An app ready to tick and the cast of its script.
pub struct Scene {
	pub runner: Runner,
	pub cast: Cast,
}

/// Why a scene could not be made.
#[derive(Debug)]
pub enum SceneError {
	/// The install the map is read from is not configured here.
	NoInstall(String),
	/// The world did not build.
	World(String),
	/// The plugins (a mod's among them) do not make a plan.
	Plan(PlanError),
}

impl Scene {
	/// Builds the scene and runs it the way `variation` says.
	pub fn new(variation: &Variation) -> Result<Scene, SceneError> {
		Scene::with_mods(variation, |_| {})
	}

	/// Builds the scene with the plugins `mods` adds to the app after the simulation's own (a mod may replace a system whatever the
	/// order the plugins are added in).
	pub fn with_mods(
		variation: &Variation,
		mods: impl FnOnce(&mut App),
	) -> Result<Scene, SceneError> {
		let (mut app, doors) = vanilla_app()?;
		mods(&mut app);
		let mut runner = app.finish().map_err(SceneError::Plan)?;
		variation.apply(&mut runner);
		let cast = populate(&mut runner, doors);
		Ok(Scene {
			runner,
			cast,
		})
	}
}

/// The app with every simulation plugin over the real map, not yet finished, and the doors the script will drive. The plugins added to
/// it are mods: the app is past `begin_mods`, so no mod can change the relative order of two simulation systems.
pub fn vanilla_app() -> Result<(App, Vec<DoorSpot>), SceneError> {
	let mut world = build_world()?;
	let doors = find_doors(&mut world);
	let intensity = read_intensity(&world);
	let mut app = App::new(&SimStage::ALL);
	app.resources.insert(WorldSeedNumber(SCENE_SEED));
	app.resources.insert(Population::new(
		SCENE_SEED,
		PopulationOptions::default(),
		Box::new(intensity),
	));
	app.add_plugin(TimePlugin::new(SimMode::Server));
	app.add_plugin(ClimatePlugin);
	app.add_plugin(ItemsPlugin::new(Quirks::default(), SimTunables::default().items));
	app.add_plugin(ActorsPlugin);
	app.add_plugin(WorldPlugin::with_terrain(Terrain::new(world)));
	app.add_plugin(NavPlugin);
	app.add_plugin(ZombiesPlugin);
	app.add_plugin(VisionPlugin);
	app.add_plugin(AudioPlugin);
	app.begin_mods();
	Ok((app, doors))
}

fn build_world() -> Result<WorldMap, SceneError> {
	let install = oracle_install().map_err(|why| SceneError::NoInstall(format!("{why:?}")))?;
	let mut setup = ErosionSetup::default_in(&repo_root());
	setup.draw_table = std::path::PathBuf::from("/nonexistent/draw-table.bin");
	let mut world = WorldBuilder::build(WorldRecipe::new(&install, setup))
		.map_err(|why| SceneError::World(why.message))?;
	for (x, y) in PLAYER_STARTS {
		world.ensure_area(SquareArea::around(x, y, LOADED_MARGIN));
	}
	Ok(world)
}

/// Looks for doors on the squares around the first player.
fn find_doors(world: &mut WorldMap) -> Vec<DoorSpot> {
	use pz_world::{ObjectKind, WorldView};
	let (cx, cy) = PLAYER_STARTS[0];
	let area = SquareArea::around(cx, cy, DOOR_SEARCH_MARGIN);
	world.ensure_area(area);
	let mut doors = Vec::new();
	for y in area.low.1..area.high.1 {
		for x in area.low.0..area.high.0 {
			let square = SquarePos::new(x, y, 0);
			let Some(found) = world.square(square) else {
				continue;
			};
			for (index, object) in found.objects().enumerate() {
				if object.kind() == ObjectKind::Door && doors.len() < SCRIPTED_DOORS {
					doors.push(DoorSpot {
						square,
						index,
					});
				}
			}
		}
	}
	doors
}

fn read_intensity(world: &WorldMap) -> IntensityTable {
	let mask = IntensityMask::new(GOLDEN_SEED_TEXT, true);
	let reader = MapIntensity::new(world, &mask);
	let chunks = PLAYER_STARTS.iter().flat_map(|&(x, y)| {
		let (chunk_x, chunk_y) = (x.div_euclid(CHUNK_SQUARES), y.div_euclid(CHUNK_SQUARES));
		(chunk_y - INTENSITY_REACH_CHUNKS..=chunk_y + INTENSITY_REACH_CHUNKS).flat_map(move |cy| {
			(chunk_x - INTENSITY_REACH_CHUNKS..=chunk_x + INTENSITY_REACH_CHUNKS)
				.map(move |cx| (cx, cy))
		})
	});
	IntensityTable::read(&reader, chunks)
}

/// Spawns the players with their views and the horde around them.
fn populate(
	runner: &mut Runner,
	doors: Vec<DoorSpot>,
) -> Cast {
	let mut cast = Cast {
		players: Vec::new(),
		viewers: Vec::new(),
		blocks: Vec::new(),
		horde: Vec::new(),
		doors,
	};
	for (index, &(x, y)) in PLAYER_STARTS.iter().enumerate() {
		let id = LocalPlayerId(index as u8);
		let player = spawn_player(runner, id, (x, y));
		cast.players.push(player);
		cast.viewers.push(spawn_view(runner, id, (x, y)));
		cast.blocks.push(spawn_block(runner, id, (x, y)));
	}
	let mut rng = WorldRng::from_seed(SCENE_SEED);
	for (index, &(x, y)) in PLAYER_STARTS.iter().enumerate() {
		let around = Position::middle_of_square(x, y, 0);
		let player = cast.players[index];
		spawn_horde(runner, &mut cast, (player, around), &mut rng);
	}
	cast
}

fn spawn_player(
	runner: &mut Runner,
	id: LocalPlayerId,
	(x, y): (i32, i32),
) -> Entity {
	let bundle = {
		let mut items = runner.resources.write::<ItemStore>().expect("the item store");
		new_character(&mut items, CharacterSpec::default())
	};
	let place = Position::middle_of_square(x, y, 0);
	let player = runner.world.spawn(bundle);
	runner
		.world
		.insert(player, (place, Facing(0.0), LocalListener(id)))
		.expect("the player was just made");
	player
}

fn spawn_view(
	runner: &mut Runner,
	id: LocalPlayerId,
	(x, y): (i32, i32),
) -> Entity {
	let tunables = runner.resources.read::<VisionTunables>().expect("vision constants");
	let state = ViewerState::on_foot(id, SquarePos::new(x, y, 0));
	let viewer = spawn_viewer(&mut runner.world, state, ViewRadius::default(), &tunables);
	drop(tunables);
	viewer
}

fn spawn_block(
	runner: &mut Runner,
	id: LocalPlayerId,
	(x, y): (i32, i32),
) -> Entity {
	let tunables = runner.resources.read::<VisionTunables>().expect("vision constants");
	let sight = ServerSight::new(id, &tunables.server);
	drop(tunables);
	runner.world.spawn((PlayerSquare(SquarePos::new(x, y, 0)), sight))
}

/// A crowd on a ring around one player; every few of them notice the player at once.
fn spawn_horde(
	runner: &mut Runner,
	cast: &mut Cast,
	(player, around): (Entity, Position),
	rng: &mut WorldRng,
) {
	let lore = ZombieLore::STOCK;
	for number in 0..HORDE_PER_PLAYER {
		let angle = std::f64::consts::TAU * number as f64 / HORDE_PER_PLAYER as f64;
		let reach =
			HORDE_RING.0 + (HORDE_RING.1 - HORDE_RING.0) * ((number * 7 % 10) as f64 / 10.0);
		let place = Position {
			x: around.x + reach * angle.cos(),
			y: around.y + reach * angle.sin(),
			level: 0,
		};
		let bundle = {
			let tunables = runner.resources.read::<ZombieTunables>().expect("zombie constants");
			new_zombie(
				&tunables,
				&lore,
				number % 11 == 0,
				place,
				Facing(angle + std::f64::consts::PI),
				rng,
			)
		};
		let zombie = runner.world.spawn(bundle);
		if number % NOTICE_EVERY == 0 {
			make_notice(runner, zombie, player);
		}
		cast.horde.push(zombie);
	}
}

pub fn make_notice(
	runner: &mut Runner,
	zombie: Entity,
	player: Entity,
) {
	use pz_zombies::{Goal, Mind, Phase};
	let mut mind = runner.world.get::<&mut Mind>(zombie).expect("a zombie's mind");
	mind.goal = Goal::Target(player);
	mind.phase = Phase::Walking;
	mind.route = None;
}

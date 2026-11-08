//! Replays one population run on the Rust population.

use std::collections::{BTreeMap, BTreeSet};

use pz_actors::placement::Position;
use pz_entities::hecs::{Entity, With, World};
use pz_world::view::SquarePos;
use pz_world::zombie_map::MapIntensity;
use pz_world::{SquareArea, WorldLoad, WorldMap, WorldView};
use pz_zombies::headless::update_population_directly;
use pz_zombies::logic::population::ground::{Ground, squares_of_chunk};
use pz_zombies::logic::population::{
	ConsoleEvent, OptionLookup, PopulationEnv, PopulationOptions, PopulationSystem,
	PopulationTunables, SitsAgainstWall, ZombieHealth, ZombieLook,
};
use pz_zombies::{SpeedKind, ZombieLore, ZombieStats, ZombieTunables};

use crate::Masks;
use crate::census::{CensusRows, GroundCheck, Written, ZombieRow};
use crate::scenario::{CensusStep, Chunk, Scenario, Step};

const CHUNK_SQUARES: i32 = 8;
/// The health a script sets on a zombie it hurts (the oracle's `modify` step).
const HURT_HEALTH: f64 = 0.1;

struct Table<'a>(&'a BTreeMap<String, f64>);

impl OptionLookup for Table<'_> {
	fn number(
		&self,
		name: &str,
	) -> Option<f64> {
		self.0.get(name).copied()
	}
}

/// Replays `scenario` once; replicate `k` draws other numbers from the same rules.
pub fn replay(
	world: &mut WorldMap,
	masks: &Masks,
	scenario: &Scenario,
	replicate: u64,
) -> Result<Written, String> {
	let options = PopulationOptions::from_lookup(&Table(&scenario.options));
	let options_reach = PopulationTunables::default().sit_search_squares;
	let seed = seed_of(&scenario.label, replicate);
	let mut population = PopulationSystem::new(seed, options, PopulationTunables::default());
	let zombie_tunables = ZombieTunables::default();
	let lore = ZombieLore::STOCK;
	let mut entities = World::new();
	let mask = if scenario.voronoi_noise {
		&masks.on
	} else {
		&masks.off
	};
	let mut written = Written::default();
	for step in &scenario.steps {
		match step {
			Step::Census(census) => {
				load_chunks(world, &census.loaded);
				let intensity = MapIntensity::new(world, mask);
				let env = PopulationEnv {
					world,
					intensity: &intensity,
					zombie_tunables: &zombie_tunables,
					lore: &lore,
				};
				update_population_directly(
					&mut entities,
					&mut population,
					&env,
					(census.age, &census.loaded),
				);
				written.add(&census_rows(census, &entities, world, &intensity));
				if !census.golden.is_empty() {
					written.add_ground_check(&ground_check(
						world,
						census,
						(options_reach, &intensity),
					));
				}
			}
			Step::Load {
				loaded,
				age,
			} => {
				load_chunks(world, loaded);
				let intensity = MapIntensity::new(world, mask);
				let env = PopulationEnv {
					world,
					intensity: &intensity,
					zombie_tunables: &zombie_tunables,
					lore: &lore,
				};
				update_population_directly(&mut entities, &mut population, &env, (*age, loaded));
			}
			Step::Clear => clear(&mut entities),
			Step::Modify {
				modulus,
				hurt_remainder,
				shift_remainder,
				shift_x,
			} => modify(&mut entities, (*modulus, *hurt_remainder, *shift_remainder), *shift_x),
			Step::Console {
				command,
				age,
			} => {
				if let Some(event) = console_event(command) {
					population.console_event(event, *age);
				}
			}
			Step::Horde {
				count,
				from,
				to,
				age,
			} => population.call_horde(*count, (*from, *to), *age),
		}
	}
	Ok(written)
}

fn seed_of(
	label: &str,
	replicate: u64,
) -> u64 {
	let hash = label.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
		(hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
	});
	hash ^ replicate.wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

fn console_event(command: &str) -> Option<ConsoleEvent> {
	match command {
		"chopper" => Some(ConsoleEvent::Chopper),
		"gunshot" => Some(ConsoleEvent::Gunshot),
		"alarm" => Some(ConsoleEvent::Alarm),
		_ => None,
	}
}

fn load_chunks(
	world: &mut WorldMap,
	chunks: &BTreeSet<Chunk>,
) {
	for &(cx, cy) in chunks {
		world.ensure_area(SquareArea::new(
			(cx * CHUNK_SQUARES, cy * CHUNK_SQUARES),
			((cx + 1) * CHUNK_SQUARES, (cy + 1) * CHUNK_SQUARES),
		));
	}
}

fn clear(entities: &mut World) {
	let zombies: Vec<Entity> = entities.iter().map(|entry| entry.entity()).collect();
	for entity in zombies {
		let _ = entities.despawn(entity);
	}
}

fn modify(
	entities: &mut World,
	(modulus, hurt, shift): (usize, usize, usize),
	shift_x: f64,
) {
	for (index, (_, position, health)) in entities
		.query_mut::<With<(Entity, &mut Position, &mut ZombieHealth), &ZombieStats>>()
		.into_iter()
		.enumerate()
	{
		if index % modulus == hurt {
			health.0 = HURT_HEALTH;
		}
		if index % modulus == shift {
			position.x += shift_x;
		}
	}
}

fn census_rows<'a>(
	census: &'a CensusStep,
	entities: &World,
	world: &WorldMap,
	intensity: &MapIntensity<'_>,
) -> CensusRows<'a> {
	use pz_world::zombie_map::ZombieIntensity;
	let chunks =
		census.listed.iter().map(|&chunk| (chunk, intensity.zombie_intensity(chunk))).collect();
	let mut query = entities.query::<(
		&Position,
		&ZombieStats,
		Option<&ZombieLook>,
		Option<&ZombieHealth>,
		Option<&SitsAgainstWall>,
	)>();
	let zombies = query
		.iter()
		.enumerate()
		.map(|(index, (position, stats, look, health, sitting))| {
			let (x, y, level) = position.square();
			ZombieRow {
				id: 1000 + index as u64,
				x: position.x,
				y: position.y,
				level,
				outfit: look.map_or_else(String::new, |look| look.outfit.0.clone()),
				female: look.is_some_and(|look| look.female),
				sitting: sitting.is_some_and(|sitting| sitting.0),
				speed_type: speed_type(stats),
				health: health.map_or(0.0, |health| health.0),
				in_room: world.room_at(SquarePos::new(x, y, level)).is_some(),
			}
		})
		.collect();
	CensusRows {
		set: &census.set,
		tag: &census.tag,
		age: census.age,
		player: census.player,
		chunks,
		zombies,
	}
}

fn speed_type(stats: &ZombieStats) -> i64 {
	match stats.kind {
		SpeedKind::Sprinter => 1,
		SpeedKind::FastShambler => 2,
		SpeedKind::Shambler | SpeedKind::Crawler => 3,
	}
}

/// How the oracle's zombies of a census stand on the engine's ground, and how often a seat by a wall can be found.
fn ground_check(
	world: &WorldMap,
	census: &CensusStep,
	(reach, intensity): (i32, &MapIntensity<'_>),
) -> GroundCheck {
	use pz_world::zombie_map::ZombieIntensity;
	let ground = Ground::new(world);
	let mut check = GroundCheck {
		tag: census.tag.clone(),
		outdoor: 0,
		outdoor_on_open_square: 0,
		outdoor_beside_wall: 0,
		sitters: 0,
		sitters_beside_wall: 0,
		open_squares: 0,
		open_squares_with_wall_in_reach: 0,
	};
	for &(x, y, sitting, in_room) in census.golden.iter().filter(|zombie| !zombie.3) {
		let (square_x, square_y) = (x.floor() as i32, y.floor() as i32);
		check.outdoor += 1;
		check.outdoor_on_open_square += usize::from(ground.is_open(square_x, square_y));
		check.outdoor_beside_wall += usize::from(ground.has_wall_beside(square_x, square_y));
		if sitting {
			check.sitters += 1;
			check.sitters_beside_wall += usize::from(ground.has_wall_beside(square_x, square_y));
		}
		let _ = in_room;
	}
	for &chunk in census.loaded.iter().filter(|&&chunk| intensity.zombie_intensity(chunk) > 0) {
		for (x, y) in squares_of_chunk(chunk).filter(|&(x, y)| ground.is_open(x, y)) {
			check.open_squares += 1;
			check.open_squares_with_wall_in_reach +=
				usize::from(!ground.wall_squares_near(x, y, reach).is_empty());
		}
	}
	check
}

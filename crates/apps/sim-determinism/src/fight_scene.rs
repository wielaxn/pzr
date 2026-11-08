//! The fight scene: zombies that reach three players and fight them, with the hits, landings and thumps the clients would report
//! scripted by tick, over a hand-made arena with a window and a door. It runs the zombies and fight plugins on the scheduler, so its
//! state hash shows whether the fight depends on the way the stages are run (ecs.md, the fight section).

use std::fmt::Write;

use pz_actors::PlayerKind;
use pz_actors::body_parts::{BodyPart, Injuries};
use pz_actors::combat::hit_on_zombie::{HitKind, HitWeapon};
use pz_actors::placement::{Facing, Position};
use pz_core::WorldRng;
use pz_entities::hecs::Entity;
use pz_entities::{Chaos, Runner};
use pz_nav::PathService;
use pz_world::ecs::resources::object_health::ObjectHealth;
use pz_world::fake::{FlatObject, FlatWorld, flat_catalog_with_types};
use pz_world::{ObjectKind, SquarePos, Terrain};
use pz_zombies::headless::ZombieWorld;
use pz_zombies::{
	Defense, Downed, Fight, FightEvents, FightReports, FightState, Goal, HitReport, LandingReport,
	Mind, NoiseQueue, Phase, SpeedOption, ThumpReport, ZombieBody, ZombieLore,
};

use crate::state_hash::{hash_component, hash_part};
use crate::variation::{CHAOS_SEED, Variation};

/// The seed of the world's random streams.
pub const FIGHT_SEED: u64 = 0x0000_0F16_4701;
/// Squares on a side of the arena.
const SIDE: i32 = 80;
/// Where the three players stand.
const PLAYER_PLACES: [(f64, f64); 3] = [(30.5, 30.5), (50.5, 30.5), (40.5, 50.5)];
/// Zombies around each player, and the ring they stand on (squares from the player).
const ZOMBIES_PER_PLAYER: usize = 20;
const RING: (f64, f64) = (3.0, 7.0);
/// The window and the door the script thumps, and the place of each in its square's list.
const WINDOW_SQUARE: (i32, i32) = (40, 40);
const DOOR_SQUARE: (i32, i32) = (44, 40);
const OBJECT_INDEX: usize = 1;
/// Script timing, in ticks.
const HIT_EVERY: u64 = 5;
const KNOCK_DOWN_EVERY: u64 = 6;
const LANDING_EVERY: u64 = 23;
const WINDOW_THUMP_EVERY: u64 = 9;
const DOOR_THUMP_EVERY: u64 = 4;
const THUMPERS_AT_DOOR: u32 = 2;
/// The tick the third player is down, and zombies near it eat.
const DOWN_AT: u64 = 400;
/// The hash is taken every this many ticks.
pub const HASH_EVERY: u64 = 10;

/// The scene: the app, its players and its zombies.
pub struct FightScene {
	pub runner: Runner,
	pub players: Vec<Entity>,
	pub zombies: Vec<Entity>,
	rng: WorldRng,
}

fn arena() -> FlatWorld {
	let tiles = [
		("floor", None, &["solidfloor"][..], &[][..]),
		("window_n", None, &["windowN", "WindowN"][..], &[][..]),
		("door_n", Some("doorN"), &["collideN", "doorN"][..], &[][..]),
	];
	let mut flat = FlatWorld::new(flat_catalog_with_types(&tiles));
	for y in 0..SIDE {
		for x in 0..SIDE {
			let mut objects = vec![FlatObject::plain("floor")];
			if (x, y) == WINDOW_SQUARE {
				objects.push(FlatObject::of_kind("window_n", ObjectKind::Window));
			}
			if (x, y) == DOOR_SQUARE {
				objects.push(FlatObject::of_kind("door_n", ObjectKind::Door));
			}
			flat = flat.with_square((x, y, 0), &objects);
		}
	}
	flat
}

impl FightScene {
	/// Builds the scene and runs it the way `variation` says.
	pub fn new(variation: &Variation) -> FightScene {
		let mut world = ZombieWorld::fighting(arena(), FIGHT_SEED);
		let players: Vec<Entity> = PLAYER_PLACES
			.iter()
			.map(|&(x, y)| {
				let player = world.spawn_player(place(x, y));
				let _ = world.runner.world.insert_one(player, Injuries::new());
				player
			})
			.collect();
		let mut zombies = Vec::new();
		for (number, &(x, y)) in PLAYER_PLACES.iter().enumerate() {
			for index in 0..ZOMBIES_PER_PLAYER {
				zombies.push(spawn_chaser(&mut world, (x, y), (number, index), players[number]));
			}
		}
		let mut runner = world.runner;
		variation.apply(&mut runner);
		FightScene {
			runner,
			players,
			zombies,
			rng: WorldRng::from_seed(FIGHT_SEED ^ 0x00C0_FFEE),
		}
	}

	/// What the clients report between the tick before and tick `tick`.
	pub fn before_tick(
		&mut self,
		tick: u64,
	) {
		if tick == DOWN_AT {
			let _ = self.runner.world.insert_one(self.players[2], Downed);
		}
		let hit = tick.is_multiple_of(HIT_EVERY).then(|| self.pick_pair());
		let landing = tick.is_multiple_of(LANDING_EVERY).then(|| {
			let (zombie, victim) = self.pick_pair();
			landing_report(zombie, victim, &mut self.rng)
		});
		let mut reports = self.runner.resources.write::<FightReports>().expect("fight reports");
		if let Some((zombie, attacker)) = hit {
			let knocks_down = tick.is_multiple_of(HIT_EVERY * KNOCK_DOWN_EVERY);
			reports.post_hit(hit_report(zombie, attacker, knocks_down));
		}
		if let Some(landing) = landing {
			reports.post_landing(landing);
		}
		if tick.is_multiple_of(WINDOW_THUMP_EVERY) {
			reports.post_thump(thump_report(self.zombies[0], WINDOW_SQUARE, 1));
		}
		if tick.is_multiple_of(DOOR_THUMP_EVERY) {
			reports.post_thump(thump_report(self.zombies[1], DOOR_SQUARE, THUMPERS_AT_DOOR));
		}
	}

	fn pick_pair(&mut self) -> (Entity, Entity) {
		let zombie = self.zombies[self.rng.below(self.zombies.len() as u64) as usize];
		let player = self.players[self.rng.below(self.players.len() as u64) as usize];
		(zombie, player)
	}
}

fn place(
	x: f64,
	y: f64,
) -> Position {
	Position {
		x,
		y,
		level: 0,
	}
}

/// A zombie on the ring around a player that has noticed the player.
fn spawn_chaser(
	world: &mut ZombieWorld,
	(x, y): (f64, f64),
	(group, index): (usize, usize),
	player: Entity,
) -> Entity {
	let angle = index as f64 / ZOMBIES_PER_PLAYER as f64 * std::f64::consts::TAU;
	let radius = RING.0 + (RING.1 - RING.0) * ((index * 7 + group) % 5) as f64 / 4.0;
	let at = place(x + radius * angle.cos(), y + radius * angle.sin());
	let speed = if index % 4 == 0 {
		SpeedOption::Sprinters
	} else {
		SpeedOption::Shamblers
	};
	let lore = ZombieLore {
		speed,
		..ZombieLore::STOCK
	};
	let zombie = world.spawn_zombie(&lore, index % 11 == 5, at, Facing::along(1.0, 0.0));
	let _ = world.make_zombie_notice(zombie, player);
	zombie
}

fn hit_report(
	zombie: Entity,
	attacker: Entity,
	knocks_down: bool,
) -> HitReport {
	HitReport {
		zombie,
		attacker,
		weapon: HitWeapon {
			kind: HitKind::Melee,
			two_handed: true,
			push_back: 0.5,
			small_blade: false,
			axe: false,
		},
		weapon_level: 2,
		strength_level: 5,
		damage_number: 6.0,
		delta: 1.0,
		held_in_both_hands: true,
		remote: false,
		ignore_damage: false,
		knocks_down,
	}
}

fn landing_report(
	zombie: Entity,
	victim: Entity,
	rng: &mut WorldRng,
) -> LandingReport {
	let part = BodyPart::ALL[rng.below(BodyPart::ALL.len() as u64) as usize];
	LandingReport {
		zombie,
		victim,
		part,
		defense: Defense {
			bite: 20.0,
			scratch: 40.0,
		},
	}
}

fn thump_report(
	zombie: Entity,
	square: (i32, i32),
	thumpers: u32,
) -> ThumpReport {
	ThumpReport {
		zombie,
		square: SquarePos::new(square.0, square.1, 0),
		index: OBJECT_INDEX,
		thumpers,
		wall_piece: false,
	}
}

/// Builds the scene and runs it for `ticks` ticks the way `variation` says. `observe` is called after every tick with the tick's number.
pub fn play(
	variation: &Variation,
	ticks: u64,
	mut observe: impl FnMut(&Runner, u64),
) -> FightScene {
	let mut scene = FightScene::new(variation);
	let mut chaos = Chaos::new(CHAOS_SEED);
	for tick in 0..ticks {
		scene.before_tick(tick);
		variation.tick(&mut scene.runner, &mut chaos);
		observe(&scene.runner, tick);
	}
	scene
}

/// The hash of the scene every `HASH_EVERY` ticks of a run.
pub fn hashes(
	variation: &Variation,
	ticks: u64,
) -> Vec<u64> {
	let mut hashes = Vec::new();
	play(variation, ticks, |runner, tick| {
		if (tick + 1).is_multiple_of(HASH_EVERY) {
			hashes.push(fight_hash(runner));
		}
	});
	hashes
}

/// A hash of everything the fight keeps: every entity's place, mind, fight state, body and injuries, the events so far, the health left
/// of what was thumped, the waiting noises and the terrain's revision.
pub fn fight_hash(runner: &Runner) -> u64 {
	hash_part(|hasher| {
		let mut entities: Vec<_> = runner.world.iter().collect();
		entities.sort_by_key(|entity| entity.entity().to_bits());
		for entity in entities {
			let _ = write!(hasher, "#{};", entity.entity().to_bits());
			hash_component::<Position>(hasher, entity);
			hash_component::<Facing>(hasher, entity);
			hash_component::<Mind>(hasher, entity);
			hash_component::<Fight>(hasher, entity);
			hash_component::<ZombieBody>(hasher, entity);
			hash_component::<Injuries>(hasher, entity);
			hash_component::<Downed>(hasher, entity);
		}
		let events = runner.resources.read::<FightEvents>().expect("events");
		let _ = write!(hasher, "events {:?}", events.events());
		let objects = runner.resources.read::<ObjectHealth>().expect("object health");
		for square in [WINDOW_SQUARE, DOOR_SQUARE] {
			let place = (SquarePos::new(square.0, square.1, 0), OBJECT_INDEX);
			let _ = write!(hasher, "health {:?};", objects.left(place));
		}
		let noises = runner.resources.read::<NoiseQueue>().expect("noises");
		let _ = write!(hasher, "noises {}", noises.len());
		let paths = runner.resources.read::<PathService>().expect("paths");
		let _ = write!(hasher, "paths {}", paths.in_flight());
		let terrain = runner.resources.read::<Terrain>().expect("terrain");
		let _ = write!(hasher, "world {:?}", terrain.view().revision());
	})
}

/// A count of what the scene did, so that a test can tell a scene that fights from one that stands there.
#[derive(Debug, Default)]
pub struct FightCensus {
	pub zombies: usize,
	pub lunging_or_attacking: usize,
	pub dead: usize,
	pub down_or_staggering: usize,
	pub eating: usize,
	pub still_chasing: usize,
	pub wounded_parts: usize,
	pub events: usize,
	pub window_health: Option<i32>,
	pub door_removed: bool,
}

impl FightCensus {
	/// Counts the scene as it stands.
	pub fn of(runner: &Runner) -> FightCensus {
		let mut census = FightCensus::default();
		let mut zombies = runner.world.query::<(&Fight, &Mind)>().with::<&ZombieBody>();
		for (fight, mind) in zombies.iter() {
			census.zombies += 1;
			match fight.0 {
				FightState::Lunging
				| FightState::Attacking {
					..
				} => census.lunging_or_attacking += 1,
				FightState::Dead => census.dead += 1,
				FightState::StaggeredBack {
					..
				}
				| FightState::Falling {
					..
				}
				| FightState::Lying {
					..
				}
				| FightState::GettingUp {
					..
				} => census.down_or_staggering += 1,
				FightState::Eating {
					..
				} => census.eating += 1,
				FightState::Free => {
					census.still_chasing += usize::from(
						matches!(mind.goal, Goal::Target(_)) && mind.phase == Phase::Walking,
					)
				}
			}
		}
		drop(zombies);
		let mut victims = runner.world.query::<&Injuries>().with::<&PlayerKind>();
		census.wounded_parts = victims
			.iter()
			.map(|injuries| {
				BodyPart::ALL.iter().filter(|p| injuries.part(**p).counts_as_injured()).count()
			})
			.sum();
		census.events = runner.resources.read::<FightEvents>().expect("events").events().len();
		census.window_health = runner
			.resources
			.read::<ObjectHealth>()
			.expect("object health")
			.left((SquarePos::new(WINDOW_SQUARE.0, WINDOW_SQUARE.1, 0), OBJECT_INDEX));
		census.door_removed = door_is_gone(runner);
		census
	}
}

fn door_is_gone(runner: &Runner) -> bool {
	let terrain = runner.resources.read::<Terrain>().expect("terrain");
	let square = SquarePos::new(DOOR_SQUARE.0, DOOR_SQUARE.1, 0);
	terrain.view().square(square).is_some_and(|found| found.objects().count() == 1)
}

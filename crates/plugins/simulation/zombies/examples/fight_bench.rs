//! Times a tick of a crowd that has reached its targets with the fight plugin against the same crowd without it (the earlier,
//! chase-only tick). Run: `cargo run --release -p pz-zombies --example fight_bench`. Set `FIGHT_BENCH_ZOMBIES` for another crowd size.
//!
//! The fight rounds post a few hit, landing and thump reports every tick, so the cost of taking and applying reports is in the number.

use std::time::Instant;

use pz_actors::body_parts::{BodyPart, Injuries};
use pz_actors::combat::hit_on_zombie::{HitKind, HitWeapon};
use pz_actors::placement::{Facing, Position};
use pz_entities::hecs::Entity;
use pz_world::SquarePos;
use pz_world::fake::{FlatObject, FlatWorld, flat_catalog_with_types};
use pz_zombies::headless::ZombieWorld;
use pz_zombies::{
	Defense, FightReports, HitReport, LandingReport, SpeedOption, ThumpReport, ZombieLore,
};

const SIDE: i32 = 120;
const PLAYERS: usize = 5;
const DEFAULT_ZOMBIES: usize = 1000;
const WARM_UP_TICKS: u64 = 900;
const ROUND_TICKS: u64 = 120;
const ROUNDS: usize = 5;
const HITS_PER_TICK: usize = 4;
const LANDINGS_PER_TICK: usize = 2;

fn arena() -> FlatWorld {
	let mut flat =
		FlatWorld::new(flat_catalog_with_types(&[("floor", None, &["solidfloor"], &[])]));
	for y in 0..SIDE {
		for x in 0..SIDE {
			flat = flat.with_square((x, y, 0), &[FlatObject::plain("floor")]);
		}
	}
	flat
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

struct Crowd {
	world: ZombieWorld,
	players: Vec<Entity>,
	zombies: Vec<Entity>,
}

fn crowd(
	count: usize,
	fights: bool,
) -> Crowd {
	let mut world = if fights {
		ZombieWorld::fighting(arena(), 11)
	} else {
		ZombieWorld::new(arena(), 11)
	};
	let players: Vec<Entity> = (0..PLAYERS)
		.map(|n| {
			let player = world.spawn_player(place(20.0 + 20.0 * n as f64, 60.5));
			let _ = world.runner.world.insert_one(player, Injuries::new());
			player
		})
		.collect();
	let mut zombies = Vec::new();
	for n in 0..count {
		let owner = n % PLAYERS;
		let angle = n as f64 * 2.399;
		let radius = 3.0 + (n % 17) as f64;
		let at =
			place(20.0 + 20.0 * owner as f64 + radius * angle.cos(), 60.5 + radius * angle.sin());
		let speed = if n % 3 == 0 {
			SpeedOption::Sprinters
		} else {
			SpeedOption::Shamblers
		};
		let lore = ZombieLore {
			speed,
			..ZombieLore::STOCK
		};
		let zombie = world.spawn_zombie(&lore, false, at, Facing::along(1.0, 0.0));
		let _ = world.make_zombie_notice(zombie, players[owner]);
		zombies.push(zombie);
	}
	Crowd {
		world,
		players,
		zombies,
	}
}

fn post_reports(
	crowd: &Crowd,
	tick: u64,
) {
	let mut reports = crowd.world.runner.resources.write::<FightReports>().expect("fight reports");
	let at = |n: usize| crowd.zombies[(tick as usize * 7 + n * 13) % crowd.zombies.len()];
	for n in 0..HITS_PER_TICK {
		reports.post_hit(HitReport {
			zombie: at(n),
			attacker: crowd.players[n % PLAYERS],
			weapon: HitWeapon {
				kind: HitKind::Melee,
				two_handed: true,
				push_back: 0.5,
				small_blade: false,
				axe: false,
			},
			weapon_level: 0,
			strength_level: 0,
			damage_number: 0.01,
			delta: 1.0,
			held_in_both_hands: true,
			remote: false,
			ignore_damage: false,
			knocks_down: tick.is_multiple_of(50),
		});
	}
	for n in 0..LANDINGS_PER_TICK {
		reports.post_landing(LandingReport {
			zombie: at(n + 5),
			victim: crowd.players[n % PLAYERS],
			part: BodyPart::ForearmLeft,
			defense: Defense::default(),
		});
	}
	reports.post_thump(ThumpReport {
		zombie: at(9),
		square: SquarePos::new(10, 10, 0),
		index: 1,
		thumpers: 1,
		wall_piece: false,
	});
}

/// Microseconds per tick, the median of `ROUNDS` rounds.
fn microseconds_per_tick(
	count: usize,
	fights: bool,
) -> f64 {
	let mut crowd = crowd(count, fights);
	for tick in 0..WARM_UP_TICKS {
		if fights {
			post_reports(&crowd, tick);
		}
		crowd.world.step();
	}
	let mut rounds: Vec<f64> = (0..ROUNDS)
		.map(|round| {
			let started = Instant::now();
			for tick in 0..ROUND_TICKS {
				if fights {
					post_reports(&crowd, WARM_UP_TICKS + round as u64 * ROUND_TICKS + tick);
				}
				crowd.world.step();
			}
			started.elapsed().as_secs_f64() * 1e6 / ROUND_TICKS as f64
		})
		.collect();
	rounds.sort_by(f64::total_cmp);
	rounds[ROUNDS / 2]
}

fn main() {
	let count = std::env::var("FIGHT_BENCH_ZOMBIES")
		.ok()
		.and_then(|text| text.parse().ok())
		.unwrap_or(DEFAULT_ZOMBIES);
	let chase = microseconds_per_tick(count, false);
	let fight = microseconds_per_tick(count, true);
	println!(
		"{count} zombies, {PLAYERS} players, {WARM_UP_TICKS} ticks of warm-up, median of {ROUNDS} rounds of {ROUND_TICKS} ticks"
	);
	println!("chase only (zombies plugin):     {chase:9.1} us per tick");
	println!("chase and fight (fight plugin):  {fight:9.1} us per tick  ({:.2}x)", fight / chase);
}

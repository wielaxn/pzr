//! F2: the fall, the time on the ground and the getting up of zombies knocked down by a report. Every zombie of the scene gets its own
//! draw from the engine's per-zombie stream.

use pz_actors::combat::hit_on_zombie::{HitKind, HitWeapon};
use pz_actors::placement::Facing;
use pz_entities::hecs::Entity;
use pz_zombies::headless::ZombieWorld;
use pz_actors::HitReport;
use pz_zombies::{Fight, FightReports, FightState};
use serde_json::{Value, json};

use super::scenes::{TICKS_PER_SECOND, arena, at, player_at};
use super::{SEED, lore_of, row, whole};

const PER_ROW: usize = 20;
const SPACING: f64 = 3.0;
const LIMIT_SECONDS: u64 = 12;

/// Ticks a zombie spent in each state of the knock-down, in the order fall, lying, getting up.
#[derive(Default, Clone, Copy)]
struct Spent {
	fall: u64,
	lying: u64,
	get_up: u64,
}

pub fn run(scene: &Value) -> Result<Vec<Value>, String> {
	let (option, count) = (whole(scene, "option")?, whole(scene, "count")? as usize);
	let mut world = ZombieWorld::fighting(arena(&[]), SEED);
	let attacker = player_at(&mut world, 1.5, 1.5);
	let zombies: Vec<Entity> = (0..count)
		.map(|n| {
			let place =
				at(5.5 + (n % PER_ROW) as f64 * SPACING, 5.5 + (n / PER_ROW) as f64 * SPACING);
			lore_of(option)
				.map(|lore| world.spawn_zombie(&lore, false, place, Facing::along(-1.0, 0.0)))
		})
		.collect::<Result<_, _>>()?;
	world.step();
	for &zombie in &zombies {
		let mut report = knock_down(zombie, attacker);
		report.knocks_down = true;
		world.runner.resources.write::<FightReports>().ok_or("no report queue")?.post_hit(report);
	}
	let mut spent = vec![Spent::default(); count];
	for _ in 0..LIMIT_SECONDS * TICKS_PER_SECOND {
		world.step();
		for (zombie, spent) in zombies.iter().zip(spent.iter_mut()) {
			match world.runner.world.get::<&Fight>(*zombie).map(|fight| fight.0) {
				Ok(FightState::Falling {
					..
				}) => spent.fall += 1,
				Ok(FightState::Lying {
					..
				}) => spent.lying += 1,
				Ok(FightState::GettingUp {
					..
				}) => spent.get_up += 1,
				_ => {}
			}
		}
	}
	let seconds = |ticks: u64| ticks as f64 / TICKS_PER_SECOND as f64;
	Ok(spent
		.iter()
		.map(|s| row("lying", json!({"option": option, "seconds": seconds(s.lying), "fall_s": seconds(s.fall), "get_up_s": seconds(s.get_up)})))
		.collect())
}

fn knock_down(
	zombie: Entity,
	attacker: Entity,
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
		weapon_level: 0,
		strength_level: 0,
		damage_number: 0.0,
		delta: 1.0,
		held_in_both_hands: true,
		remote: false,
		ignore_damage: false,
		damage_multiplier: 1.0,
		knocks_down: true,
	}
}

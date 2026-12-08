//! F3: how long a hit staggers a zombie, for the weapon and Strength level of each measured set.

use pz_actors::combat::hit_on_zombie::{HitKind, HitWeapon};
use pz_actors::placement::Facing;
use pz_zombies::headless::ZombieWorld;
use pz_actors::HitReport;
use pz_zombies::{Fight, FightReports, FightState};
use serde_json::{Value, json};

use super::scenes::{TICKS_PER_SECOND, arena, at, player_at};
use super::{SEED, number, row, whole};

const LIMIT_SECONDS: u64 = 5;

pub fn run(scene: &Value) -> Result<Vec<Value>, String> {
	let weapon = HitWeapon {
		kind: HitKind::Melee,
		two_handed: scene["two_handed"].as_bool().unwrap_or(false),
		push_back: number(scene, "push_back")? as f32,
		small_blade: scene["small_blade"].as_bool().unwrap_or(false),
		axe: scene["axe"].as_bool().unwrap_or(false),
	};
	let mut world = ZombieWorld::fighting(arena(&[]), SEED);
	let zombie = world.spawn_zombie(
		&super::scenes::lore(pz_zombies::SpeedOption::Shamblers, 2, 2),
		false,
		at(30.5, 30.5),
		Facing::along(-1.0, 0.0),
	);
	let attacker = player_at(&mut world, 29.5, 30.5);
	world.step();
	let report = HitReport {
		zombie,
		attacker,
		weapon,
		weapon_level: 0,
		strength_level: whole(scene, "strength_level")? as u8,
		damage_number: 1.0,
		delta: 1.0,
		held_in_both_hands: weapon.two_handed,
		remote: false,
		ignore_damage: false,
		damage_multiplier: 1.0,
		knocks_down: false,
	};
	world.runner.resources.write::<FightReports>().ok_or("no report queue")?.post_hit(report);
	let mut staggered = 0_u64;
	for _ in 0..LIMIT_SECONDS * TICKS_PER_SECOND {
		world.step();
		if matches!(
			world.runner.world.get::<&Fight>(zombie).map(|f| f.0),
			Ok(FightState::StaggeredBack { .. })
		) {
			staggered += 1;
		}
	}
	Ok(vec![row(
		"stagger",
		json!({"set": scene["set"], "weapon_mod": scene["weapon_mod"], "seconds": staggered as f64 / TICKS_PER_SECOND as f64}),
	)])
}

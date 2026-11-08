//! F1: where a chase lunges, attacks and stops. One zombie of a speed option stands `start_distance` squares east of a standing player,
//! made aware of it; the run ends when the first attack state begins.

use pz_actors::placement::Facing;
use pz_zombies::Fight;
use pz_zombies::headless::ZombieWorld;
use serde_json::{Value, json};

use super::scenes::{TICKS_PER_SECOND, arena, at, player_at};
use super::{SEED, lore_of, number, row, whole};

const PLAYER: (f64, f64) = (40.5, 40.5);
const LIMIT_SECONDS: u64 = 30;

pub fn run(scene: &Value) -> Result<Vec<Value>, String> {
	let (distance, option) = (number(scene, "start_distance")?, whole(scene, "speed_option")?);
	let mut world = ZombieWorld::fighting(arena(&[]), SEED);
	let player = player_at(&mut world, PLAYER.0, PLAYER.1);
	let zombie = world.spawn_zombie(
		&lore_of(option)?,
		false,
		at(PLAYER.0 + distance, PLAYER.1),
		Facing::along(-1.0, 0.0),
	);
	world.make_zombie_notice(zombie, player).map_err(|e| format!("{e:?}"))?;
	let (mut lunge_start, mut attack_start) = (None, None);
	for _ in 0..LIMIT_SECONDS * TICKS_PER_SECOND {
		world.step();
		let name = world.runner.world.get::<&Fight>(zombie).ok().and_then(|f| f.0.reported_name());
		let apart = match (world.position(zombie), world.position(player)) {
			(Ok(zombie), Ok(player)) => zombie.flat_distance_to(player),
			_ => f64::NAN,
		};
		match name {
			Some("lunge") if lunge_start.is_none() => lunge_start = Some(apart),
			Some("attack") => {
				attack_start = Some(apart);
				break;
			}
			_ => {}
		}
	}
	Ok(vec![row(
		"chase",
		json!({
			"id": scene["id"],
			"speed_option": option,
			"start": distance,
			"lunge_start": lunge_start,
			"attack_start": attack_start,
			"lunge_end": attack_start,
		}),
	)])
}

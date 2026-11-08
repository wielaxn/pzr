//! F8: eating. One zombie begins to eat a downed player `from_body` squares away and is watched for 40 s.

use pz_actors::placement::Facing;
use pz_zombies::headless::ZombieWorld;
use pz_zombies::{Downed, Fight, FightState};
use serde_json::{Value, json};

use super::scenes::{TICKS_PER_SECOND, arena, at, lore, player_at};
use super::{SEED, number, row};

const BODY: (f64, f64) = (40.5, 40.5);
const WATCH_SECONDS: u64 = 40;
const WAIT_SECONDS: u64 = 10;

pub fn run(scene: &Value) -> Result<Vec<Value>, String> {
	let from_body = number(scene, "from_body")?;
	let mut world = ZombieWorld::fighting(arena(&[]), SEED);
	let body = player_at(&mut world, BODY.0, BODY.1);
	world.runner.world.insert_one(body, Downed).map_err(|e| format!("{e:?}"))?;
	let place = at(BODY.0 - from_body, BODY.1);
	let zombie = world.spawn_zombie(
		&lore(pz_zombies::SpeedOption::Sprinters, 2, 2),
		false,
		place,
		Facing::along(1.0, 0.0),
	);
	world.make_zombie_notice(zombie, body).map_err(|e| format!("{e:?}"))?;
	let eating = |world: &ZombieWorld| {
		matches!(
			world.runner.world.get::<&Fight>(zombie).map(|f| f.0),
			Ok(FightState::Eating { .. })
		)
	};
	let mut waited = 0;
	while !eating(&world) && waited < WAIT_SECONDS * TICKS_PER_SECOND {
		world.step();
		waited += 1;
	}
	let start = world.position(zombie).map_err(|e| format!("{e:?}"))?;
	let mut ate = 0_u64;
	for _ in 0..WATCH_SECONDS * TICKS_PER_SECOND {
		world.step();
		ate += u64::from(eating(&world));
	}
	let end = world.position(zombie).map_err(|e| format!("{e:?}"))?;
	let body_at = world.position(body).map_err(|e| format!("{e:?}"))?;
	let (moved, to_body) =
		((end.x - start.x).hypot(end.y - start.y), (end.x - body_at.x).hypot(end.y - body_at.y));
	let from_body = (start.x - body_at.x).hypot(start.y - body_at.y);
	let cos = if moved > 0.0 {
		((end.x - start.x) * (body_at.x - start.x) + (end.y - start.y) * (body_at.y - start.y))
			/ (moved * from_body)
	} else {
		0.0
	};
	Ok(vec![row(
		"eat",
		json!({"id": scene["id"], "from_body": from_body, "to_body": to_body, "creep": moved, "cos_to_body": cos, "seconds": ate as f64 / TICKS_PER_SECOND as f64}),
	)])
}

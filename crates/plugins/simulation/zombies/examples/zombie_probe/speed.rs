//! The walking speeds (client-rates Z1): zombies of each kind, on a ring round a player, are made to notice it and walk toward it for 3 s
//! in the open; the row lists the speed each walked.

use pz_actors::placement::Facing;
use pz_entities::hecs::Entity as Handle;
use pz_zombies::{AcuityOption, SpeedKind, SpeedOption, ZombieLore};
use serde_json::{Value, json};

use crate::scenes::{TICKS_PER_SECOND, at, open_world, player_at};

const WALK_SECONDS: u64 = 3;
const ANSWER_SECONDS: u64 = 1;
const ZOMBIES_PER_KIND: usize = 150;
/// The zombies stand on a ring round the player, inside the distance at which a target is dropped.
const RING_RADIUS: f64 = 16.0;
const PLAYER_SQUARE: f64 = 40.5;

pub fn run(scene: &Value) -> Result<Value, String> {
	let crawler = scene["crawler"].as_bool().unwrap_or(false);
	let option = match scene["option"].as_u64().ok_or("speed: no option")? {
		1 => SpeedOption::Sprinters,
		2 => SpeedOption::FastShamblers,
		3 => SpeedOption::Shamblers,
		_ => SpeedOption::Random,
	};
	let lore = ZombieLore {
		speed: option,
		sight: AcuityOption::Fixed(2),
		hearing: AcuityOption::Fixed(2),
		..ZombieLore::STOCK
	};
	let mut world = open_world(scene["seed"].as_u64().unwrap_or(1));
	let player = player_at(&mut world, PLAYER_SQUARE, PLAYER_SQUARE);
	let zombies: Vec<(Handle, f64)> = (0..ZOMBIES_PER_KIND)
		.map(|i| {
			let angle = i as f64 / ZOMBIES_PER_KIND as f64 * std::f64::consts::TAU;
			let place = at(
				PLAYER_SQUARE + RING_RADIUS * angle.cos(),
				PLAYER_SQUARE + RING_RADIUS * angle.sin(),
			);
			let zombie = world.spawn_zombie(&lore, crawler, place, Facing::along(1.0, 0.0));
			world.make_zombie_notice(zombie, player).map_err(|e| e.to_string())?;
			Ok((zombie, angle))
		})
		.collect::<Result<_, String>>()?;
	// the routes are asked for in the first update and answered over the next ones (a burst of 150 requests: 8 at the third update and 4 more
	// at each after it, navigation N15); the speed is read after all are answered
	world.run_ticks(ANSWER_SECONDS * TICKS_PER_SECOND);
	let starts: Vec<_> = zombies
		.iter()
		.map(|(z, _)| world.position(*z))
		.collect::<Result<_, _>>()
		.map_err(|e| e.to_string())?;
	let started = world.tick();
	world.run_ticks(WALK_SECONDS * TICKS_PER_SECOND);
	let seconds = (world.tick().0 - started.0) as f64 / TICKS_PER_SECOND as f64;
	let mut speeds = Vec::new();
	for ((zombie, _), start) in zombies.iter().zip(starts) {
		let kind = world.zombie_stats(*zombie).map_err(|e| e.to_string())?.kind;
		let here = world.position(*zombie).map_err(|e| e.to_string())?;
		speeds.push(
			json!({ "kind": kind_name(kind), "speed": start.flat_distance_to(here) / seconds }),
		);
	}
	Ok(json!({ "kind": "speed", "option": scene["option"], "crawler": crawler, "speeds": speeds }))
}

fn kind_name(kind: SpeedKind) -> &'static str {
	match kind {
		SpeedKind::Sprinter => "sprinter",
		SpeedKind::FastShambler => "fast_shambler",
		SpeedKind::Shambler => "shambler",
		SpeedKind::Crawler => "crawler",
	}
}

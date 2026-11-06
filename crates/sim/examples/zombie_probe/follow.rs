//! How a zombie follows a route (navigation N16 to N22), one scene each: the same hand-built arenas as `tests/zombies.rs`, a zombie made
//! to notice the player as the oracle's scripts did, and the numbers the spec states read off the run.

use pz_actors::placement::Facing;
use pz_world::ObjectKind;
use pz_world::fake::FlatObject;
use pz_zombies::{SpeedOption, ZombieState};
use serde_json::{Value, json};

use crate::scenes::{
	TICKS_PER_SECOND, arena, at, chaser, crossing_arena, east, lore, open_world, player_at,
	position, run_seconds, span, state, state_durations, wall_column, world_over, zombie_at,
};

pub fn run(scene: &Value) -> Result<Value, String> {
	let case = scene["case"].as_str().ok_or("follow: no case")?;
	let values = match case {
		"straight" => straight(),
		"corner" => corner(),
		"repath" => repath(),
		"window_open" => crossing(vec![FlatObject::plain("hole_n")], 12.0),
		"window_closed" => crossing(
			vec![
				FlatObject::plain("hole_n"),
				FlatObject::of_kind("window_wall_n", ObjectKind::Window),
			],
			60.0,
		),
		"fence" => crossing(vec![FlatObject::plain("low_fence_n")], 12.0),
		"door" => door(),
		"no_route" => no_route(),
		"drop" => drop_distance(),
		other => return Err(format!("follow: unknown case {other}")),
	};
	Ok(json!({ "kind": "follow", "case": case, "values": values }))
}

/// N16: a zombie on a clear line walks at its own speed.
fn straight() -> Value {
	let mut world = open_world(11);
	let zombie = zombie_at(&mut world, 30.5, 40.5, east(), 2, 2);
	let player = player_at(&mut world, 42.5, 40.5);
	chaser(&mut world, zombie, player);
	run_seconds(&mut world, 0.5);
	let start = position(&world, zombie);
	run_seconds(&mut world, 6.0);
	let speed = start.flat_distance_to(position(&world, zombie)) / 6.0;
	json!({ "speed": speed, "own_speed": world.zombie_stats(zombie).map_or(0.0, |s| s.walk_speed) })
}

/// N16: no slowing at a corner.
fn corner() -> Value {
	let mut world = world_over(arena(&wall_column(40, 36, 44)), 12);
	let lore = lore(SpeedOption::FastShamblers, 2, 2);
	let zombie = world.spawn_zombie(&lore, false, at(34.5, 40.5), Facing::along(1.0, 0.0));
	let player = player_at(&mut world, 46.5, 40.5);
	chaser(&mut world, zombie, player);
	run_seconds(&mut world, 0.2);
	let mut last = position(&world, zombie);
	let mut walked = 0.0;
	for _ in 0..(8 * TICKS_PER_SECOND) {
		world.step();
		let now = position(&world, zombie);
		walked += last.flat_distance_to(now);
		last = now;
	}
	json!({ "walked": walked, "own_speed": world.zombie_stats(zombie).map_or(0.0, |s| s.walk_speed), "seconds": 8.0 })
}

/// N22: the route is walked to its corner before it is asked for again.
fn repath() -> Value {
	let mut world = world_over(arena(&wall_column(40, 30, 50)), 13);
	let lore = lore(SpeedOption::FastShamblers, 2, 2);
	let zombie = world.spawn_zombie(&lore, false, at(36.5, 40.5), Facing::along(1.0, 0.0));
	let player = player_at(&mut world, 44.5, 40.5);
	chaser(&mut world, zombie, player);
	run_seconds(&mut world, 1.0);
	let before = position(&world, zombie);
	let _ = world.set_position(player, at(34.5, 46.5));
	run_seconds(&mut world, 1.0);
	let after = position(&world, zombie);
	json!({ "dx": after.x - before.x, "dy": after.y - before.y })
}

/// N17 to N19: seconds in each state while crossing something on the way to the player.
fn crossing(pieces: Vec<FlatObject>, seconds: f64) -> Value {
	let mut world = crossing_arena(pieces);
	let zombie = zombie_at(&mut world, 40.5, 38.5, east(), 2, 2);
	let player = player_at(&mut world, 40.5, 42.5);
	chaser(&mut world, zombie, player);
	let spans = state_durations(&mut world, zombie, seconds);
	json!({
		"hit_s": span(&spans, ZombieState::HitWindow),
		"climb_window_s": span(&spans, ZombieState::ClimbWindow),
		"climb_fence_s": span(&spans, ZombieState::ClimbFence),
		"through": position(&world, zombie).y > 40.9,
	})
}

/// N17: a lone zombie at a closed door stands, and neither opens it nor hits it.
fn door() -> Value {
	let mut world = crossing_arena(vec![FlatObject::of_kind("door_n", ObjectKind::Door)]);
	let zombie = zombie_at(&mut world, 40.5, 38.5, east(), 2, 2);
	let player = player_at(&mut world, 40.5, 42.5);
	chaser(&mut world, zombie, player);
	run_seconds(&mut world, 60.0);
	let here = position(&world, zombie);
	json!({ "y": here.y, "idle": state(&world, zombie) == ZombieState::Idle, "sounds": world.sounds_waiting() })
}

/// N20: with no route the zombie stands still and asks again about every 1.45 s.
fn no_route() -> Value {
	let ring: Vec<_> = (44..=48)
		.flat_map(|i| {
			[(44, i), (48, i), (i, 44), (i, 48)]
				.into_iter()
				.map(|(x, y)| (x, y, vec![FlatObject::plain("crate")]))
		})
		.collect();
	let mut world = world_over(arena(&ring), 14);
	let zombie = zombie_at(&mut world, 40.5, 46.5, east(), 2, 2);
	let player = player_at(&mut world, 46.5, 46.5);
	chaser(&mut world, zombie, player);
	run_seconds(&mut world, 0.3);
	let start = position(&world, zombie);
	let (mut previous, mut requests) = (ZombieState::Idle, 0);
	for _ in 0..(45 * TICKS_PER_SECOND) {
		world.step();
		let now = state(&world, zombie);
		if now == ZombieState::PathFind && previous != ZombieState::PathFind {
			requests += 1;
		}
		previous = now;
	}
	json!({ "requests": requests, "seconds": 45.0, "moved": start.flat_distance_to(position(&world, zombie)) })
}

/// N21: a target walking away at 1.2 squares per second is dropped at about 17 squares.
fn drop_distance() -> Value {
	let mut world = open_world(15);
	let zombie = zombie_at(&mut world, 20.5, 40.5, east(), 2, 2);
	let player = player_at(&mut world, 28.5, 40.5);
	chaser(&mut world, zombie, player);
	let mut dropped_at = None;
	for _ in 0..(40 * TICKS_PER_SECOND) {
		let p = position(&world, player);
		let _ = world.set_position(player, at(p.x + 1.2 / TICKS_PER_SECOND as f64, p.y));
		world.step();
		if world
			.zombie_mind(zombie)
			.is_ok_and(|mind| mind.target().is_none())
		{
			dropped_at = Some(position(&world, player).x - position(&world, zombie).x);
			break;
		}
	}
	json!({ "distance": dropped_at })
}

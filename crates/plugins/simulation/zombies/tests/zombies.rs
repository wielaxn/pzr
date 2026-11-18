//! The first zombie behaviour in a running world: hearing, sight, following a route and crossing what is on it
//! (spec `sim/noise-hearing.md` N3 to N8, `sim/client-rates.md` Z1 and S1 to S8, `sim/navigation.md` N16 to N22; design `zombies.md`).
//!
//! Every number below is a number of the spec. The statistical rules are checked at 5 sigma or against the measured ranges.

use pz_actors::placement::{Facing, Position};
use pz_entities::hecs::Entity as Handle;
use pz_world::ObjectKind;
use pz_world::fake::FlatObject;
use pz_zombies::headless::ZombieWorld as World;
use pz_zombies::{Goal, Phase, SpeedOption, ZombieLore, ZombieState};

#[path = "../examples/shared/zombie_scenes.rs"]
mod scenes;
use scenes::*;

// ---------------------------------------------------------------- hearing

// spec: noise-hearing N6. A sound in reach: the zombie stays idle for 0 to 0.8 s, turns for 2.1 to 3.75 s, then walks toward the spot.
#[test]
fn a_zombie_that_hears_a_sound_leaves_idle_turns_and_walks_to_it() {
	let mut world = open_world(5);
	let zombie = zombie_at(&mut world, 40.5, 40.5, east(), 2, 2);
	world.post_sound(shout(34, 40, 13, 20));
	let left = seconds_until(&mut world, 2.0, |w| state(w, zombie) != ZombieState::Idle)
		.expect("it leaves idle");
	assert!(left <= 0.85, "left idle after {left}");
	assert_eq!(state(&world, zombie), ZombieState::TurnAlerted);
	let walking = seconds_until(&mut world, 6.0, |w| {
		matches!(state(w, zombie), ZombieState::WalkToward | ZombieState::PathFind)
	})
	.expect("it starts to walk");
	assert!((2.0..=3.95).contains(&walking), "turned for {walking}");
	let before = position(&world, zombie);
	run_seconds(&mut world, 3.0);
	let after = position(&world, zombie);
	assert!(after.x < before.x - 1.0, "it walks west toward the sound");
}

// spec: noise-hearing N5. Out of reach (radius 13, hearing 2, 14 squares away) nothing happens, and a sharp ear (statistic 1) reaches 3 times as far.
#[test]
fn only_a_zombie_in_reach_responds() {
	let mut world = open_world(6);
	let deaf = zombie_at(&mut world, 54.5, 40.5, east(), 2, 2);
	let sharp = zombie_at(&mut world, 54.5, 50.5, east(), 2, 1);
	world.post_sound(shout(40, 40, 13, 20));
	world.post_sound(shout(40, 50, 13, 20));
	run_seconds(&mut world, 1.5);
	assert_eq!(state(&world, deaf), ZombieState::Idle);
	assert_ne!(state(&world, sharp), ZombieState::Idle);
}

// spec: noise-hearing N6 over 300 zombies: leave-idle in 0 to 0.8 s (median 0.55), turn 2.1 to 3.75 s (median 2.65), walking from 0.1 to 4.55 s.
#[test]
fn the_reaction_timing_stays_in_the_measured_ranges() {
	let mut world = open_world(7);
	let zombies: Vec<Handle> = (0..300)
		.map(|i| {
			zombie_at(&mut world, 30.5 + f64::from(i % 20), 20.5 + f64::from(i / 20), east(), 2, 2)
		})
		.collect();
	world.post_sound(shout(40, 25, 60, 60));
	let (mut left, mut walk) = (vec![None; zombies.len()], vec![None; zombies.len()]);
	for tick in 0..(6 * TICKS_PER_SECOND) {
		for (i, z) in zombies.iter().enumerate() {
			let s = state(&world, *z);
			if left[i].is_none() && s != ZombieState::Idle {
				left[i] = Some(seconds_of(tick));
			}
			if walk[i].is_none() && matches!(s, ZombieState::WalkToward | ZombieState::PathFind) {
				walk[i] = Some(seconds_of(tick));
			}
		}
		world.step();
	}
	let never: Vec<usize> = (0..zombies.len()).filter(|i| left[*i].is_none()).collect();
	assert!(
		never.is_empty(),
		"{never:?} {:?}",
		never.iter().map(|i| world.zombie_mind(zombies[*i]).unwrap()).collect::<Vec<_>>()
	);
	let left: Vec<f64> = left.into_iter().flatten().collect();
	let walk: Vec<f64> = walk.into_iter().flatten().collect();
	assert_eq!(left.len(), 300);
	assert_eq!(walk.len(), 300);
	assert!(left.iter().all(|t| *t <= 0.85));
	assert!(
		walk.iter().all(|t| (2.1..=4.65).contains(t)),
		"{:?}",
		walk.iter().cloned().fold(f64::NAN, f64::max)
	);
	let median = |mut v: Vec<f64>| {
		v.sort_by(f64::total_cmp);
		v[v.len() / 2]
	};
	assert!((0.45..0.65).contains(&median(left)));
	assert!((2.85..3.45).contains(&median(walk)), "median walk start");
}

// spec: noise-hearing N9 (oracle): a zombie that has a target ignores a sound on the far side.
#[test]
fn a_zombie_with_a_target_ignores_sounds() {
	let mut world = open_world(8);
	let zombie = zombie_at(&mut world, 40.5, 40.5, east(), 2, 1);
	player_at(&mut world, 48.5, 40.5);
	run_seconds(&mut world, 0.1);
	world.post_sound(shout(20, 40, 40, 40));
	run_seconds(&mut world, 5.0);
	let mind = world.zombie_mind(zombie).expect("a mind");
	assert!(matches!(mind.goal, Goal::Target(_)));
	assert!(position(&world, zombie).x > 40.5, "it walked toward the player, not the sound");
}

// ---------------------------------------------------------------- sight

fn noticed_after(
	world: &mut World,
	zombie: Handle,
) -> bool {
	run_seconds(world, 0.2);
	world.zombie_mind(zombie).expect("a mind").target().is_some()
}

// spec: client-rates S1/S2/S6: within 10 squares and the cone a zombie of normal sight notices at once; 120 degrees off it does not.
#[test]
fn a_zombie_notices_a_player_in_its_cone_at_once_and_not_behind_it() {
	let mut world = open_world(9);
	player_at(&mut world, 46.5, 40.5);
	let ahead = zombie_at(&mut world, 40.5, 40.5, east(), 2, 2);
	let behind = zombie_at(&mut world, 40.5, 42.5, Facing::along(-1.0, 0.5), 2, 2);
	assert!(noticed_after(&mut world, ahead));
	assert!(!noticed_after(&mut world, behind));
	assert_eq!(state(&world, behind), ZombieState::Idle);
}

// spec: client-rates S2: a quarter of the zombies of normal sight notice a player 15 squares away (5 sigma over 400 zombies).
#[test]
fn a_quarter_of_the_zombies_notice_at_fifteen_squares() {
	let mut world = open_world(10);
	player_at(&mut world, 55.5, 40.5);
	let zombies: Vec<Handle> = (0..400)
		.map(|i| {
			// on the arc 15 squares west of the player, within 60 degrees of straight west, each facing the player
			let angle = (f64::from(i) / 399.0 - 0.5) * 120f64.to_radians();
			let (x, y) = (55.5 - 15.0 * angle.cos(), 40.5 + 15.0 * angle.sin());
			zombie_at(&mut world, x, y, Facing::along(55.5 - x, 40.5 - y), 2, 2)
		})
		.collect();
	run_seconds(&mut world, 0.2);
	let noticed = zombies
		.iter()
		.filter(|z| world.zombie_mind(**z).expect("a mind").target().is_some())
		.count() as f64;
	let expected = 0.25 * 400.0;
	let five_sigma = 5.0 * (400.0_f64 * 0.25 * 0.75).sqrt();
	assert!((noticed - expected).abs() <= five_sigma, "{noticed} of 400");
}

// ---------------------------------------------------------------- following

// spec: client-rates Z1 and navigation N16: a zombie on a clear line walks straight at the target at its own speed.
#[test]
fn a_zombie_walks_straight_at_its_own_walking_speed() {
	let mut world = open_world(11);
	let zombie = zombie_at(&mut world, 30.5, 40.5, east(), 2, 2);
	player_at(&mut world, 40.5, 40.5);
	run_seconds(&mut world, 0.5);
	assert_eq!(state(&world, zombie), ZombieState::WalkToward);
	let (start, t0) = (position(&world, zombie), world.tick());
	run_seconds(&mut world, 6.0);
	let (end, t1) = (position(&world, zombie), world.tick());
	let speed = start.flat_distance_to(end) / seconds_of(t1.0 - t0.0);
	let wanted = world.zombie_stats(zombie).expect("stats").walk_speed;
	assert!((speed - wanted).abs() < 0.005, "{speed} against {wanted}");
}

// spec: navigation N16: no slowing at a corner. A route round the end of a wall is walked at the walking speed all the way.
#[test]
fn a_route_with_turns_is_walked_at_the_same_speed() {
	let mut world = world_over(arena(&wall_column(40, 36, 44)), 12);
	let zombie =
		world.spawn_zombie(&lore(SpeedOption::FastShamblers, 2, 2), false, at(34.5, 40.5), east());
	let player = player_at(&mut world, 46.5, 40.5);
	chaser(&mut world, zombie, player);
	run_seconds(&mut world, 0.2);
	let mut walked = 0.0;
	let mut last = position(&world, zombie);
	let ticks = 8 * TICKS_PER_SECOND;
	for _ in 0..ticks {
		world.step();
		let now = position(&world, zombie);
		walked += last.flat_distance_to(now);
		last = now;
	}
	let wanted = world.zombie_stats(zombie).expect("stats").walk_speed * 8.0;
	assert!((walked - wanted).abs() < 0.01, "{walked} against {wanted}");
	assert!(last.y < 36.0 || last.x > 40.0, "it went round the wall");
}

// spec: navigation N22: the route is walked to its next corner before it is asked for again; the target moving does not turn the zombie.
#[test]
fn the_zombie_keeps_walking_to_the_corner_when_the_target_moves() {
	let mut world = world_over(arena(&wall_column(40, 30, 50)), 13);
	let zombie =
		world.spawn_zombie(&lore(SpeedOption::FastShamblers, 2, 2), false, at(36.5, 40.5), east());
	let player = player_at(&mut world, 44.5, 40.5);
	chaser(&mut world, zombie, player);
	run_seconds(&mut world, 1.0);
	assert_eq!(state(&world, zombie), ZombieState::PathFind);
	let heading_before = position(&world, zombie);
	// the target goes to the zombie's side, where a straight line is clear
	world.set_position(player, at(34.5, 46.5)).expect("moved");
	run_seconds(&mut world, 1.0);
	let moved = position(&world, zombie);
	let (dx, dy) = (moved.x - heading_before.x, moved.y - heading_before.y);
	assert!(dy < -0.3, "still going north to the end of the wall: {dx} {dy}");
}

// spec: navigation N20: with no route the zombie stands still and asks again about every 1.45 s (path find 0.52 s, then idle).
#[test]
fn with_no_route_the_zombie_stands_and_asks_again_every_1_45_seconds() {
	let ring: Vec<Extra> = (44..=48)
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
	let (mut previous, mut cycles) = (ZombieState::Idle, 0);
	for _ in 0..(45 * TICKS_PER_SECOND) {
		world.step();
		let now = state(&world, zombie);
		if now == ZombieState::PathFind && previous != ZombieState::PathFind {
			cycles += 1;
		}
		previous = now;
	}
	let end = position(&world, zombie);
	assert!(start.flat_distance_to(end) < 1e-9, "it did not move");
	// 45 s / 1.45 s = 31 requests
	assert!((29..=33).contains(&cycles), "{cycles} requests");
}

// spec: navigation N21: a target that walks out of reach is dropped at about 17 squares (kept to 16.9, gone at 17.8).
#[test]
fn a_target_out_of_reach_is_dropped_at_about_seventeen_squares() {
	let mut world = open_world(15);
	let zombie = zombie_at(&mut world, 20.5, 40.5, east(), 2, 2);
	let player = player_at(&mut world, 28.5, 40.5);
	run_seconds(&mut world, 0.2);
	assert!(world.zombie_mind(zombie).expect("a mind").target().is_some());
	let mut dropped_at = None;
	for _ in 0..(40 * TICKS_PER_SECOND) {
		let p = position(&world, player);
		world.set_position(player, at(p.x + 1.2 / 60.0, p.y)).expect("moved");
		world.step();
		if world.zombie_mind(zombie).expect("a mind").target().is_none() {
			dropped_at = Some(position(&world, player).x - position(&world, zombie).x);
			break;
		}
	}
	let distance = dropped_at.expect("the target is dropped");
	assert!((16.9..=17.8).contains(&distance), "{distance}");
}

// ---------------------------------------------------------------- crossings

// spec: navigation N18: an open or smashed window is climbed through in 4.0 s.
#[test]
fn a_zombie_climbs_through_a_window_without_a_sash_in_four_seconds() {
	let mut world = crossing_arena(vec![FlatObject::plain("hole_n")]);
	let zombie = zombie_at(&mut world, 40.5, 38.5, east(), 2, 2);
	let player = player_at(&mut world, 40.5, 42.5);
	chaser(&mut world, zombie, player);
	let spans = state_durations(&mut world, zombie, 12.0);
	let climb = span(&spans, ZombieState::ClimbWindow).expect("it climbs");
	assert!((climb - 4.0).abs() < 0.1, "{climb}");
	assert!(position(&world, zombie).y > 40.9, "it is through");
}

// spec: navigation N18: a closed window is hit for about 42 s (17 hits of 3 on the glass of 50), then climbed in 4.0 s.
#[test]
fn a_zombie_breaks_a_closed_window_by_hitting_it_and_then_climbs() {
	let window = FlatObject::of_kind("window_wall_n", ObjectKind::Window);
	let mut world = crossing_arena(vec![FlatObject::plain("hole_n"), window]);
	let zombie = zombie_at(&mut world, 40.5, 38.5, east(), 2, 2);
	let player = player_at(&mut world, 40.5, 42.5);
	chaser(&mut world, zombie, player);
	let spans = state_durations(&mut world, zombie, 60.0);
	let hit = span(&spans, ZombieState::HitWindow).expect("it hits the window");
	assert!((40.1..=42.0).contains(&hit), "{hit}");
	let climb = span(&spans, ZombieState::ClimbWindow).expect("it climbs after");
	assert!((climb - 4.0).abs() < 0.1, "{climb}");
}

// spec: navigation N19: a low fence is hopped in 4.33 s.
#[test]
fn a_zombie_hops_a_low_fence_in_four_and_a_third_seconds() {
	let mut world = crossing_arena(vec![FlatObject::plain("low_fence_n")]);
	let zombie = zombie_at(&mut world, 40.5, 38.5, east(), 2, 2);
	let player = player_at(&mut world, 40.5, 42.5);
	chaser(&mut world, zombie, player);
	let spans = state_durations(&mut world, zombie, 12.0);
	let hop = span(&spans, ZombieState::ClimbFence).expect("it hops");
	assert!((hop - 4.33).abs() < 0.1, "{hop}");
}

// spec: navigation N17: a lone zombie does not open or hit a closed door; it stands at it.
#[test]
fn a_lone_zombie_stands_at_a_closed_door_and_does_nothing_to_it() {
	let door = FlatObject::of_kind("door_n", ObjectKind::Door);
	let mut world = crossing_arena(vec![door]);
	let zombie = zombie_at(&mut world, 40.5, 38.5, east(), 2, 2);
	let player = player_at(&mut world, 40.5, 42.5);
	chaser(&mut world, zombie, player);
	run_seconds(&mut world, 60.0);
	let at_door = position(&world, zombie);
	assert!(at_door.y < 40.0 && at_door.y > 39.0, "{at_door:?}");
	assert_eq!(state(&world, zombie), ZombieState::Idle);
	assert!(world.zombie_mind(zombie).expect("a mind").target().is_some());
	assert_eq!(world.sounds_waiting(), 0, "no thump");
}

// ---------------------------------------------------------------- determinism

fn crowd(seed: u64) -> World {
	let mut world = world_over(arena(&wall_column(40, 30, 50)), seed);
	for i in 0..60 {
		let x = 20.5 + f64::from(i % 10) * 1.5;
		let y = 30.5 + f64::from(i / 10) * 3.0;
		world.spawn_zombie(&ZombieLore::STOCK, false, at(x, y), east());
	}
	player_at(&mut world, 60.5, 40.5);
	world.post_sound(shout(30, 40, 50, 50));
	world
}

fn fingerprint(world: &World) -> Vec<(f64, f64)> {
	world
		.runner
		.world
		.query::<(&Position, &pz_zombies::Mind)>()
		.iter()
		.map(|(p, _)| (p.x, p.y))
		.collect()
}

// time-and-determinism: the same seed gives the same world after the same ticks, a different seed gives another.
#[test]
fn the_same_seed_gives_the_same_crowd() {
	let (mut first, mut second, mut other) = (crowd(21), crowd(21), crowd(22));
	for world in [&mut first, &mut second, &mut other] {
		world.run_ticks(20 * TICKS_PER_SECOND);
	}
	assert_eq!(fingerprint(&first), fingerprint(&second));
	assert_ne!(fingerprint(&first), fingerprint(&other));
	let moved = fingerprint(&first)
		.iter()
		.zip(fingerprint(&crowd(21)))
		.filter(|(a, b)| a.0 != b.0 || a.1 != b.1)
		.count();
	assert!(moved > 0, "the crowd moved");
}

#[test]
fn phase_is_idle_for_a_new_zombie() {
	let mut world = open_world(30);
	let zombie = zombie_at(&mut world, 10.5, 10.5, east(), 2, 2);
	assert_eq!(world.zombie_mind(zombie).expect("a mind").phase, Phase::Idle);
}

// ---------------------------------------------------------------- wandering

fn wanderer_at(
	world: &mut World,
	x: f64,
	y: f64,
) -> Handle {
	let zombie = zombie_at(world, x, y, east(), 2, 2);
	world.runner.world.insert_one(zombie, pz_zombies::Wanderer::default()).expect("it exists");
	zombie
}

// spec ZC21: an idle zombie that wanders does not move before the shortest wait (400 units, 1.5 times longer when dry: 20 s) and has set off by
// the longest (1,000 units, 50 s), to a square inside the reach (4 west or north, 3 east or south).
#[test]
fn a_wandering_zombie_sets_off_after_its_wait_to_a_square_in_reach() {
	let mut world = open_world(41);
	let zombie = wanderer_at(&mut world, 20.5, 20.5);
	run_seconds(&mut world, 19.5);
	assert_eq!(position(&world, zombie), at(20.5, 20.5), "no wander before the shortest wait");
	let mut set_off_at = None;
	for second in 20..=55 {
		run_seconds(&mut world, 1.0);
		if world.zombie_mind(zombie).expect("a mind").phase != Phase::Idle && set_off_at.is_none() {
			set_off_at = Some(second);
		}
	}
	let set_off_at = set_off_at.expect("it set off within the longest wait");
	assert!((20..=51).contains(&set_off_at), "set off after {set_off_at} s");
	let goal = world.zombie_mind(zombie).expect("a mind").goal;
	let Goal::Spot {
		x,
		y,
		..
	} = goal
	else {
		// it already arrived and went idle again; where it stands is the check
		let here = position(&world, zombie);
		assert!((16.0..=24.0).contains(&here.x) && (16.0..=24.0).contains(&here.y), "{here:?}");
		return;
	};
	assert!((16..=23).contains(&x) && (16..=23).contains(&y), "spot {x}, {y}");
}

// spec ZC21: after it arrives the zombie is idle again and wanders again; over a few minutes it moves more than once.
#[test]
fn a_wandering_zombie_wanders_again_after_arriving() {
	let mut world = open_world(42);
	let zombie = wanderer_at(&mut world, 20.5, 20.5);
	let mut spots = std::collections::BTreeSet::new();
	for _ in 0..300 {
		run_seconds(&mut world, 1.0);
		if let Goal::Spot {
			x,
			y,
			..
		} = world.zombie_mind(zombie).expect("a mind").goal
		{
			spots.insert((x, y));
		}
	}
	assert!(spots.len() >= 4, "it set off {} times in five minutes", spots.len());
}

// spec ZC21: zombies that do not wander (no marker: the inert and the indoor ones) stay where they are.
#[test]
fn a_zombie_without_the_wander_marker_stays_put() {
	let mut world = open_world(43);
	let zombie = zombie_at(&mut world, 20.5, 20.5, east(), 2, 2);
	run_seconds(&mut world, 120.0);
	assert_eq!(position(&world, zombie), at(20.5, 20.5));
}

// spec ZC21 and the chase: a wandering zombie that notices the player drops the wander and chases.
#[test]
fn a_wandering_zombie_that_notices_a_player_follows_the_player() {
	let mut world = open_world(44);
	let zombie = wanderer_at(&mut world, 20.5, 20.5);
	let player = player_at(&mut world, 28.5, 20.5);
	run_seconds(&mut world, 1.0);
	assert_eq!(world.zombie_mind(zombie).expect("a mind").goal, Goal::Target(player));
}

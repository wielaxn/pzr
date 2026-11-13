//! The fight on the scheduler: the cycle after a chase (lunge, attack, stagger, knock-down, eat), the damage and death of a zombie,
//! the wounds of an attack and the thumps on doors and windows (spec `sim/client-rates.md` Z2 to Z5, `sim/combat-hit.md`,
//! `sim/zombie-behaviour.md` B2 to B5, `sim/injury-medicine.md` W6).

#[path = "../examples/shared/zombie_scenes.rs"]
mod scenes;

use pz_actors::body_parts::{BodyPart, Injuries};
use pz_actors::combat::hit_on_zombie::{HitKind, HitWeapon};
use pz_actors::combat::zombie_wound::ZombieWoundKind;
use pz_actors::placement::Facing;
use pz_entities::hecs::Entity;
use pz_world::ecs::resources::object_health::ObjectHealth;
use pz_world::ecs::resources::state_requests::{StateRequest, StateRequests};
use pz_world::fake::FlatObject;
use pz_world::{ObjectKind, ObjectState, SquarePos, StateChange, Terrain};
use pz_zombies::headless::ZombieWorld as World;
use pz_zombies::{
	Defense, Downed, Fight, FightEvent, FightEvents, FightReports, FightState, HitReport,
	LandingReport, SpeedOption, ThumpReport, ZombieBody,
};
use scenes::*;

const SEED: u64 = 77;

fn fighting_world() -> World {
	World::fighting(arena(&[]), SEED)
}

fn state_of(
	world: &World,
	zombie: Entity,
) -> FightState {
	world.runner.world.get::<&Fight>(zombie).map_or(FightState::Free, |fight| fight.0)
}

fn body_of(
	world: &World,
	zombie: Entity,
) -> ZombieBody {
	*world.runner.world.get::<&ZombieBody>(zombie).expect("the zombie has a body")
}

fn name_of(
	world: &World,
	zombie: Entity,
) -> Option<&'static str> {
	state_of(world, zombie).reported_name()
}

fn reports(
	world: &World,
	post: impl FnOnce(&mut FightReports),
) {
	post(&mut world.runner.resources.write::<FightReports>().expect("the report queue"));
}

fn take_events(world: &World) -> Vec<FightEvent> {
	world.runner.resources.write::<FightEvents>().expect("the events").take_all()
}

fn bat() -> HitWeapon {
	HitWeapon {
		kind: HitKind::Melee,
		two_handed: true,
		push_back: 0.5,
		small_blade: false,
		axe: false,
	}
}

fn hit(
	zombie: Entity,
	attacker: Entity,
) -> HitReport {
	HitReport {
		zombie,
		attacker,
		weapon: bat(),
		weapon_level: 0,
		strength_level: 0,
		damage_number: 1.0,
		delta: 1.0,
		held_in_both_hands: true,
		remote: false,
		ignore_damage: false,
		knocks_down: false,
	}
}

/// A zombie facing west at (30.5, 30.5) and a player one square west of it, after the first tick (which gives the zombie its body).
fn zombie_and_attacker(world: &mut World) -> (Entity, Entity) {
	let zombie = zombie_at(world, 30.5, 30.5, Facing::along(-1.0, 0.0), 2, 2);
	let attacker = player_at(world, 29.5, 30.5);
	world.step();
	(zombie, attacker)
}

/// A shambler at (`x`, 40.5) that has noticed the player.
fn chasing_zombie(
	world: &mut World,
	x: f64,
	player: Entity,
) -> Entity {
	let zombie = zombie_at(world, x, 40.5, east(), 2, 2);
	chaser(world, zombie, player)
}

/// The ticks at which the zombie's fight state changed, with the state it changed to, during `seconds`.
fn fight_changes(
	world: &mut World,
	zombie: Entity,
	seconds: f64,
) -> Vec<(u64, FightState)> {
	let mut changes = Vec::new();
	let mut last = None;
	for _ in 0..(seconds * TICKS_PER_SECOND as f64) as u64 {
		let now = state_of(world, zombie);
		if last != Some(now) {
			changes.push((world.tick().0, now));
			last = Some(now);
		}
		world.step();
	}
	changes
}

// spec F1, Z3: a chase lunges from about 3.4 squares until it touches the target (0.68 squares), then attacks in cycles of 1.32 s.
#[test]
fn a_zombie_that_reaches_its_target_lunges_to_contact_and_attacks_cycle_after_cycle() {
	let mut world = fighting_world();
	let player = player_at(&mut world, 37.5, 40.5);
	let zombie = chasing_zombie(&mut world, 30.5, player);
	let distance =
		|world: &World| position(world, zombie).flat_distance_to(position(world, player));
	let (mut lunge_start, mut attack_start) = (None, None);
	let mut changes = Vec::new();
	let mut last = None;
	for _ in 0..(14 * TICKS_PER_SECOND) {
		let now = state_of(&world, zombie);
		if last != Some(now) {
			changes.push((world.tick().0, now));
			last = Some(now);
			match now.reported_name() {
				Some("lunge") => lunge_start = lunge_start.or(Some(distance(&world))),
				Some("attack") => attack_start = attack_start.or(Some(distance(&world))),
				_ => {}
			}
		}
		world.step();
	}
	let names: Vec<_> = changes.iter().map(|(_, state)| state.reported_name()).collect();
	assert_eq!(names[..4], [None, Some("lunge"), Some("attack"), Some("attack")], "{names:?}");
	let lunge_start = lunge_start.expect("it lunged");
	assert!((3.3..=3.45).contains(&lunge_start), "the lunge starts near 3.4: {lunge_start}");
	let attack_start = attack_start.expect("it attacked");
	assert!((attack_start - 0.68).abs() < 0.01, "the attack starts in contact: {attack_start}");
	assert_eq!(changes[3].0 - changes[2].0, 79, "an attack cycle lasts 1.32 s");
}

// spec F1, Z2: a lunge moves the zombie at the lunge speed, 1.525 squares a second for a shambler.
#[test]
fn a_lunge_runs_at_the_lunge_speed() {
	let mut world = fighting_world();
	let player = player_at(&mut world, 36.5, 40.5);
	let zombie = chasing_zombie(&mut world, 30.5, player);
	seconds_until(&mut world, 20.0, |w| name_of(w, zombie) == Some("lunge")).expect("it lunges");
	let from = position(&world, zombie);
	world.run_ticks(30);
	let moved = position(&world, zombie).flat_distance_to(from);
	assert!((moved - 1.525 * 0.5).abs() < 0.06, "half a second of lunge: {moved}");
}

// spec F8: a zombie in contact with a downed target eats it without a break and shuffles at most 0.25 squares toward it in the first
// 0.75 s, then stays still.
#[test]
fn a_zombie_eats_a_downed_target_and_shuffles_toward_it_once() {
	let mut world = fighting_world();
	let player = player_at(&mut world, 31.1, 40.5);
	world.runner.world.insert_one(player, Downed).expect("the player exists");
	let zombie = chasing_zombie(&mut world, 30.5, player);
	seconds_until(&mut world, 5.0, |w| name_of(w, zombie) == Some("eat body")).expect("it eats");
	let start = position(&world, zombie);
	world.run_ticks(60);
	let shuffled = position(&world, zombie);
	let moved = shuffled.flat_distance_to(start);
	assert!(moved > 0.1 && moved <= 0.25, "{moved}");
	assert!(shuffled.x > start.x && (shuffled.y - start.y).abs() < 1e-9, "straight at the body");
	world.run_ticks(2400);
	assert_eq!(position(&world, zombie), shuffled, "still after the shuffle");
	assert_eq!(name_of(&world, zombie), Some("eat body"), "no break in 40 s");
}

// spec B3: the stock Toughness option gives a health of 0.58 to 3.8, and every zombie has one after the first tick.
#[test]
fn every_zombie_gets_a_health_from_the_toughness_option() {
	let mut world = fighting_world();
	let zombies: Vec<_> =
		(0..40).map(|n| zombie_at(&mut world, 10.5 + f64::from(n), 20.5, east(), 2, 2)).collect();
	world.step();
	let healths: Vec<f32> = zombies.iter().map(|z| body_of(&world, *z).health).collect();
	assert!(healths.iter().all(|h| (0.58..=3.8).contains(h)), "{healths:?}");
	assert!(healths.iter().any(|h| *h > 2.5) && healths.iter().any(|h| *h < 1.5), "{healths:?}");
}

// spec combat-hit H1, H3, H4, H5: a bat in both hands at level 0 against a zombie that faces the attacker does 0.45; the health
// falls by 0.15 of it; the zombie staggers back for 0.68 s and the hit is counted.
#[test]
fn a_hit_takes_health_staggers_the_zombie_and_is_counted() {
	let mut world = fighting_world();
	let (zombie, attacker) = zombie_and_attacker(&mut world);
	let before = body_of(&world, zombie);
	let start = position(&world, zombie);
	reports(&world, |queue| queue.post_hit(hit(zombie, attacker)));
	world.step();
	let after = body_of(&world, zombie);
	assert!((before.health - after.health - 0.0675).abs() < 1e-6, "{before:?} {after:?}");
	assert_eq!(after.recent_hits, 1);
	assert_eq!(name_of(&world, zombie), Some("stagger back"));
	world.run_ticks(20);
	let pushed = position(&world, zombie);
	assert!(
		pushed.x > start.x + 0.4 && pushed.y == start.y,
		"pushed away from the attacker: {pushed:?}"
	);
	world.run_ticks(30);
	assert!(
		!matches!(state_of(&world, zombie), FightState::StaggeredBack { .. }),
		"0.68 s is over"
	);
	let events = take_events(&world);
	assert!(
		matches!(events[0], FightEvent::ZombieHit { damage_number, .. } if damage_number == 1.0)
	);
}

// spec combat-hit H1: from behind the zombie takes 1.5 times as much; H4: later hits escalate.
#[test]
fn a_hit_from_behind_and_repeated_hits_do_more() {
	let mut world = fighting_world();
	let zombie = zombie_at(&mut world, 30.5, 30.5, east(), 2, 2);
	let attacker = player_at(&mut world, 29.5, 30.5);
	world.step();
	let mut lost = Vec::new();
	for _ in 0..5 {
		let before = body_of(&world, zombie).health;
		reports(&world, |queue| queue.post_hit(hit(zombie, attacker)));
		world.step();
		lost.push((before - body_of(&world, zombie).health) / 0.15);
	}
	let expected = [0.675, 0.675, 0.675, 0.675 * 3.0, 0.675 * 4.5];
	for (lost, expected) in lost.iter().zip(expected) {
		assert!((lost - expected).abs() < 1e-5, "{lost} against {expected}");
	}
}

// spec combat-hit H3, H7: the hit that takes the last health kills; the events are the hit and then the death.
#[test]
fn a_hit_that_empties_the_health_kills_the_zombie() {
	let mut world = fighting_world();
	let (zombie, attacker) = zombie_and_attacker(&mut world);
	world.runner.world.get::<&mut ZombieBody>(zombie).expect("body").health = 0.05;
	reports(&world, |queue| queue.post_hit(hit(zombie, attacker)));
	world.step();
	assert_eq!(state_of(&world, zombie), FightState::Dead);
	assert_eq!(body_of(&world, zombie).health, 0.0);
	let events = take_events(&world);
	assert!(
		matches!(events[1], FightEvent::ZombieDied { zombie: z, killer, .. } if z == zombie && killer == attacker)
	);
	reports(&world, |queue| queue.post_hit(hit(zombie, attacker)));
	world.step();
	assert!(take_events(&world).is_empty(), "a dead zombie takes no more hits");
}

// spec F2: a knocked-down zombie falls 1.17 s, lies for a time from the measured spread (0.97 to 3.10 s), gets up in 2.40 s, and is free again.
#[test]
fn a_knocked_down_zombie_falls_lies_and_gets_up() {
	let mut world = fighting_world();
	let (zombie, attacker) = zombie_and_attacker(&mut world);
	let mut knock = hit(zombie, attacker);
	knock.knocks_down = true;
	reports(&world, |queue| queue.post_hit(knock));
	let start = world.tick().0;
	let changes = fight_changes(&mut world, zombie, 9.0);
	let names: Vec<_> = changes.iter().map(|(_, state)| state.reported_name()).collect();
	assert_eq!(names[..5], [None, Some("fall down"), Some("on ground"), Some("get up"), None]);
	assert_eq!(changes[2].0 - start, 71, "the fall: 1.17 s from the tick after the hit");
	let lying = (changes[3].0 - changes[2].0) as f64 / TICKS_PER_SECOND as f64;
	assert!((0.96..=3.11).contains(&lying), "lying: {lying} s");
	assert_eq!(changes[4].0 - changes[3].0, 144, "getting up: 2.40 s");
}

fn wounded_world() -> (World, Entity, Entity) {
	let mut world = fighting_world();
	let (zombie, victim) = zombie_and_attacker(&mut world);
	world.runner.world.insert_one(victim, Injuries::new()).expect("the victim exists");
	(world, zombie, victim)
}

fn wounds_of_many_attacks(
	defense: Defense,
	attacks: usize,
) -> Vec<FightEvent> {
	let (mut world, zombie, victim) = wounded_world();
	for _ in 0..attacks {
		reports(&world, |queue| {
			queue.post_landing(LandingReport {
				zombie,
				victim,
				part: BodyPart::UpperArmLeft,
				defense,
			})
		});
	}
	world.step();
	take_events(&world)
}

fn share_of(
	events: &[FightEvent],
	kind: ZombieWoundKind,
	made: bool,
) -> f64 {
	let counted = events.iter().filter(|event| match event {
		FightEvent::WoundMade {
			kind: k,
			..
		} => made && *k == kind,
		FightEvent::WoundStopped {
			kind: k,
			..
		} => !made && *k == kind,
		_ => false,
	});
	counted.count() as f64 / events.len() as f64
}

// spec injury-medicine W6: an attack on a bare part always makes a wound of the asked part: bite 0.386, laceration 0.424, scratch 0.190.
#[test]
fn an_attack_on_a_bare_part_always_wounds_it_with_the_measured_mix() {
	let events = wounds_of_many_attacks(Defense::default(), 4000);
	assert_eq!(events.len(), 4000);
	for (kind, share) in [
		(ZombieWoundKind::Bite, 0.386),
		(ZombieWoundKind::Laceration, 0.424),
		(ZombieWoundKind::Scratch, 0.190),
	] {
		let seen = share_of(&events, kind, true);
		let five_sigma = 5.0 * (share * (1.0 - share) / 4000.0_f64).sqrt();
		assert!((seen - share).abs() < five_sigma, "{kind:?}: {seen} against {share}");
	}
	assert!(events.iter().all(|event| matches!(event, FightEvent::WoundMade { .. })));
}

// spec injury-medicine W6, clothing H1: the defense of the kind is the chance to be stopped; a bite defense of 100 stops every bite and
// nothing else.
#[test]
fn clothing_stops_the_wounds_of_the_kind_it_defends_against() {
	let events = wounds_of_many_attacks(
		Defense {
			bite: 100.0,
			scratch: 0.0,
		},
		2000,
	);
	assert_eq!(share_of(&events, ZombieWoundKind::Bite, true), 0.0);
	assert!(share_of(&events, ZombieWoundKind::Bite, false) > 0.3);
	assert_eq!(share_of(&events, ZombieWoundKind::Laceration, false), 0.0);
	let stopped_half = wounds_of_many_attacks(
		Defense {
			bite: 50.0,
			scratch: 50.0,
		},
		4000,
	);
	let stopped =
		stopped_half.iter().filter(|e| matches!(e, FightEvent::WoundStopped { .. })).count();
	let share = stopped as f64 / 4000.0;
	assert!((share - 0.5).abs() < 5.0 * (0.25_f64 / 4000.0).sqrt(), "{share}");
}

#[test]
fn a_wound_sets_the_part_asked_and_no_other() {
	let (mut world, zombie, victim) = wounded_world();
	reports(&world, |queue| {
		queue.post_landing(LandingReport {
			zombie,
			victim,
			part: BodyPart::Head,
			defense: Defense::default(),
		})
	});
	world.step();
	let injuries = world.runner.world.get::<&Injuries>(victim).expect("injuries");
	assert!(injuries.part(BodyPart::Head).counts_as_injured());
	assert!(
		BodyPart::ALL
			.iter()
			.filter(|p| **p != BodyPart::Head)
			.all(|p| !injuries.part(*p).counts_as_injured())
	);
	assert!(injuries.part(BodyPart::Head).additional_pain >= 17.0);
}

fn arena_with(
	window: bool,
	door: bool,
) -> World {
	let mut extra: Vec<Extra> = Vec::new();
	if window {
		extra.push((40, 40, vec![FlatObject::of_kind("window_n", ObjectKind::Window)]));
	}
	if door {
		extra.push((44, 40, vec![FlatObject::of_kind("door_n", ObjectKind::Door)]));
	}
	World::fighting(arena(&extra), SEED)
}

fn thump(
	zombie: Entity,
	square: (i32, i32),
	thumpers: u32,
) -> ThumpReport {
	ThumpReport {
		zombie,
		square: SquarePos::new(square.0, square.1, 0),
		index: 1,
		thumpers,
		wall_piece: false,
	}
}

fn health_left(
	world: &World,
	square: (i32, i32),
) -> Option<i32> {
	let health = world.runner.resources.read::<ObjectHealth>().expect("object health");
	health.left((SquarePos::new(square.0, square.1, 0), 1))
}

// spec B5, W2: a window of 50 takes 3 a thump from a Normal zombie and breaks at the 17th; the break reaches the terrain.
#[test]
fn seventeen_thumps_break_a_window() {
	let mut world = arena_with(true, false);
	let zombie = zombie_at(&mut world, 40.5, 42.5, east(), 2, 2);
	assert_eq!(world.zombie_stats(zombie).expect("stats").strength, 3);
	for number in 1..=16 {
		reports(&world, |queue| queue.post_thump(thump(zombie, (40, 40), 1)));
		world.step();
		// the world takes the damage in the World stage of the next tick
		let taken = if number == 1 {
			None
		} else {
			Some(50 - 3 * (number - 1))
		};
		assert_eq!(health_left(&world, (40, 40)), taken);
	}
	assert!(world.sounds_waiting() > 0, "a thump is a noise");
	world.step();
	assert_eq!(health_left(&world, (40, 40)), Some(2));
	reports(&world, |queue| queue.post_thump(thump(zombie, (40, 40), 1)));
	world.run_ticks(2);
	let terrain = world.runner.resources.read::<Terrain>().expect("terrain");
	let view = terrain.view();
	let square = view.square(SquarePos::new(40, 40, 0)).expect("square");
	match view.object_state(square.object(1).expect("window")) {
		ObjectState::Window(window) => assert!(window.smashed),
		other => panic!("not a window: {other:?}"),
	}
}

// spec B5, D7: a door takes nothing from a lone zombie and 3 a thump from two; it is removed when its 500 are gone.
#[test]
fn a_door_needs_two_thumpers_and_is_removed_when_broken() {
	let mut world = arena_with(false, true);
	let zombie = zombie_at(&mut world, 44.5, 42.5, east(), 2, 2);
	reports(&world, |queue| queue.post_thump(thump(zombie, (44, 40), 1)));
	world.step();
	assert_eq!(health_left(&world, (44, 40)), None, "a lone zombie does nothing to a door");
	for _ in 0..166 {
		reports(&world, |queue| queue.post_thump(thump(zombie, (44, 40), 2)));
		world.step();
	}
	world.step();
	assert_eq!(health_left(&world, (44, 40)), Some(2));
	reports(&world, |queue| queue.post_thump(thump(zombie, (44, 40), 2)));
	world.run_ticks(2);
	let terrain = world.runner.resources.read::<Terrain>().expect("terrain");
	let view = terrain.view();
	let square = view.square(SquarePos::new(44, 40, 0)).expect("square");
	assert_eq!(square.objects().count(), 1, "only the floor is left");
}

// spec F5: a crawler never thumps: no damage, no noise.
#[test]
fn a_crawler_does_not_thump() {
	let mut world = arena_with(true, false);
	let crawler =
		world.spawn_zombie(&lore(SpeedOption::Shamblers, 2, 2), true, at(40.5, 42.5), east());
	reports(&world, |queue| queue.post_thump(thump(crawler, (40, 40), 3)));
	world.run_ticks(3);
	assert_eq!(health_left(&world, (40, 40)), None);
	assert_eq!(world.sounds_waiting(), 0);
}

// spec F4: a thump on a door with planks hurts the planks (a quarter of the strength each with four) and the door behind loses nothing,
// even from one thumper.
#[test]
fn a_thump_on_a_barricade_hurts_the_barricade_and_not_the_door() {
	let mut world = arena_with(false, true);
	let zombie = zombie_at(&mut world, 44.5, 42.5, east(), 2, 2);
	let square = SquarePos::new(44, 40, 0);
	let mut requests = world.runner.resources.write::<StateRequests>().expect("state requests");
	requests.0.push(StateRequest {
		pos: square,
		index: 1,
		change: StateChange::StartBarricade,
	});
	for _ in 0..4 {
		requests.0.push(StateRequest {
			pos: square,
			index: 1,
			change: StateChange::AddPlank {
				health: 1000,
			},
		});
	}
	drop(requests);
	world.step();
	for _ in 0..6 {
		reports(&world, |queue| queue.post_thump(thump(zombie, (44, 40), 1)));
		world.step();
	}
	world.run_ticks(2);
	let terrain = world.runner.resources.read::<Terrain>().expect("terrain");
	let view = terrain.view();
	let door = view.square(square).expect("square").object(1).expect("door");
	let barricade = view.object_state(door).barricade().copied().expect("barricade");
	assert_eq!(barricade.health(), 995, "six thumps of strength 3");
	drop(view);
	drop(terrain);
	assert_eq!(health_left(&world, (44, 40)), None, "the door behind loses nothing");
}

// spec F4: a thump on a wall piece takes an eighth of a point per thumper whatever the strength: two thumpers, 16 thumps, 4 points.
#[test]
fn a_thump_on_a_wall_piece_takes_an_eighth_per_thumper() {
	let mut world = World::fighting(arena(&[(50, 40, vec![FlatObject::plain("crate")])]), SEED);
	let zombie = zombie_at(&mut world, 50.5, 42.5, east(), 2, 2);
	for _ in 0..16 {
		let mut report = thump(zombie, (50, 40), 2);
		report.wall_piece = true;
		reports(&world, |queue| queue.post_thump(report));
		world.step();
	}
	world.run_ticks(2);
	assert_eq!(health_left(&world, (50, 40)), Some(296));
}

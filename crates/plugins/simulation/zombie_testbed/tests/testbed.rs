//! The zombie testbed headless: a placed zombie stands idle with a health and a skin, and the hits of `spec/sim/combat-hit.md` take its health,
//! push it, stagger it, knock it down and kill it.

mod support;

use pz_actors::ZombieKind;
use pz_actors::combat::hit_on_zombie::{HitKind, HitWeapon};
use pz_actors::placement::Facing;
use pz_player::Separation;
use pz_zombie_testbed::{DebugHit, PlacementRequest, ZombiePlacements, ZombieSkin};
use pz_zombies::ZombieBody;
use pz_zombies::logic::population::ZombieLook;
use pz_zombies::{FightEvent, FightState, Inert, Mind, SpeedOption, ZombieLore, ZombieTunables};
use support::*;

const SEED: u64 = 31;

fn request_at(
	x: f64,
	y: f64,
	health: f32,
) -> PlacementRequest {
	let mut request = PlacementRequest::new(at(x, y), west(), "Generic01");
	request.health = Some(health);
	request
}

// spec zombie-catalogue ZC29 and the owner's brief: a placed zombie is a zombie (kind, stats, mind), dressed in its outfit, with the health asked for
// and a skin of the four, and it stands where it was put.
#[test]
fn a_placed_zombie_has_its_look_skin_and_health() {
	let mut bed = Bed::new(SEED, None);
	let mut request = PlacementRequest::new(at(20.5, 20.5), west(), "Police");
	request.female = true;
	request.health = Some(1.8);
	request.skin_index = Some(2);
	request.rot_stage = Some(3);
	let zombie = bed.place(request);
	let world = &bed.runner.world;
	assert!(world.get::<&ZombieKind>(zombie).is_ok() && world.get::<&Inert>(zombie).is_ok());
	let look = world.get::<&ZombieLook>(zombie).expect("a look");
	assert_eq!((look.outfit.0.as_str(), look.female), ("Police", true));
	let skin = *world.get::<&ZombieSkin>(zombie).expect("a skin");
	assert_eq!(skin.texture_name(true), "F_ZedBody03_level3");
	assert_eq!(bed.body(zombie).health, 1.8);
	assert_eq!(bed.fight(zombie), FightState::Free);
	assert_eq!(bed.position(zombie), at(20.5, 20.5));
}

// A zombie with no health asked for gets the Toughness option's draw (B3: 0.58 to 3.8 at the stock) and a skin from the four, drawn from its
// own stream: the same world places the same zombies.
#[test]
fn drawn_values_are_in_their_ranges_and_repeat_with_the_seed() {
	let place_ten = |seed| {
		let mut bed = Bed::new(seed, None);
		(0..10)
			.map(|n| {
				let zombie = bed.place(PlacementRequest::new(
					at(10.5 + f64::from(n), 5.5),
					west(),
					"Generic01",
				));
				let skin = *bed.runner.world.get::<&ZombieSkin>(zombie).unwrap();
				(bed.body(zombie).health, skin)
			})
			.collect::<Vec<_>>()
	};
	let first = place_ten(SEED);
	assert!(first.iter().all(|(health, skin)| (0.58..=3.8).contains(health) && skin.index < 4));
	assert!((1..=3).contains(&first[0].1.rot_stage));
	assert_eq!(first, place_ten(SEED));
	assert_ne!(first, place_ten(SEED + 1));
}

// A zombie of the testbed notices nothing: a player three squares in front of it, in the open, for ten seconds, does not move it. A plain
// zombie of the same stats in the same place notices the player (the control).
#[test]
fn the_placed_zombie_stays_idle_where_a_plain_one_chases() {
	let mut bed = Bed::new(SEED, None);
	let zombie = bed.place(request_at(20.5, 20.5, 2.0));
	bed.player_at(17.5, 20.5);
	let tunables = bed.runner.resources.read::<ZombieTunables>().expect("tunables").clone();
	let lore = ZombieLore {
		speed: SpeedOption::Shamblers,
		..ZombieLore::STOCK
	};
	let mut rng = pz_core::WorldRng::from_seed(3);
	let plain = pz_zombies::new_zombie(
		&tunables,
		&lore,
		false,
		at(20.5, 24.5),
		Facing::along(-1.0, 0.0),
		&mut rng,
	);
	let plain = bed.runner.world.spawn(plain);
	let _ = bed.player_at(17.5, 24.5);
	bed.run_ticks(10 * TICKS_PER_SECOND);
	assert_eq!(bed.position(zombie), at(20.5, 20.5));
	assert!(bed.runner.world.get::<&Mind>(zombie).unwrap().is_free());
	assert!(
		!bed.runner.world.get::<&Mind>(plain).unwrap().is_free(),
		"the control zombie did not notice the player"
	);
}

fn the_hit(
	bed: &mut Bed,
	zombie: pz_entities::hecs::Entity,
	attacker: pz_entities::hecs::Entity,
) {
	bed.post_hit(bat_hit(zombie, attacker));
	bed.step();
}

// spec combat-hit H1, H3, H4, H5: the bat in both hands at level 0 against a zombie that faces the attacker does 0.45 damage, the health falls by
// 0.15 of it (0.0675), the counter is 1, the zombie staggers back for 0.68 s and is pushed away; the force is 1.5 and the modifier 0.375.
#[test]
fn the_first_hit_takes_the_specs_health_and_staggers_and_pushes() {
	let mut bed = Bed::new(SEED, None);
	let zombie = bed.place(request_at(20.5, 20.5, 2.0));
	let attacker = bed.player_at(19.5, 20.5);
	the_hit(&mut bed, zombie, attacker);
	let body = bed.body(zombie);
	assert!((2.0 - body.health - 0.0675).abs() < 1e-6, "{body:?}");
	assert_eq!(body.recent_hits, 1);
	let last = body.last_hit.expect("the hit is remembered");
	assert_eq!((last.hit_force, last.stagger_time_mod, last.attacker_in_front), (1.5, 0.375, true));
	assert_eq!(bed.fight(zombie).reported_name(), Some("stagger back"));
	bed.run_ticks(30);
	let pushed = bed.position(zombie);
	assert!(pushed.x > 20.9 && pushed.y == 20.5, "pushed away from the attacker: {pushed:?}");
	bed.run_ticks(30);
	assert_eq!(bed.fight(zombie), FightState::Free, "0.68 s is over");
}

// spec H1: from behind the zombie takes half as much again; H5: a hit from the side or behind is not "in front".
#[test]
fn a_hit_from_behind_does_half_as_much_again_and_says_so() {
	let mut bed = Bed::new(SEED, None);
	let zombie = bed.place(request_at(20.5, 20.5, 2.0));
	let attacker = bed.player_at(21.5, 20.5);
	the_hit(&mut bed, zombie, attacker);
	assert!((2.0 - bed.body(zombie).health - 0.10125).abs() < 1e-6);
	assert_eq!(bed.body(zombie).last_hit.map(|hit| hit.attacker_in_front), Some(false));
}

// spec H1, H4: the recent-hit escalation is 1, 1, 1, 3, 4.5 for the first five hits.
#[test]
fn repeated_hits_escalate_after_the_third() {
	let mut bed = Bed::new(SEED, None);
	let zombie = bed.place(request_at(20.5, 20.5, 50.0));
	let attacker = bed.player_at(19.5, 20.5);
	let mut lost = Vec::new();
	for _ in 0..5 {
		let before = bed.body(zombie).health;
		the_hit(&mut bed, zombie, attacker);
		lost.push((before - bed.body(zombie).health) / 0.0675);
	}
	for (lost, expected) in lost.iter().zip([1.0, 1.0, 1.0, 3.0, 4.5]) {
		assert!((lost - expected).abs() < 1e-4, "{lost:?}");
	}
}

// spec H3: a firearm takes the whole damage from the health and adds nothing to the counter; H8-like: the force of a remote hit is 0.
#[test]
fn a_firearm_hit_takes_its_damage_whole_and_is_not_counted() {
	let mut bed = Bed::new(SEED, None);
	let zombie = bed.place(request_at(20.5, 20.5, 2.0));
	let attacker = bed.player_at(19.5, 20.5);
	let mut shot = bat_hit(zombie, attacker);
	shot.weapon = HitWeapon {
		kind: HitKind::Ranged,
		two_handed: false,
		push_back: 0.3,
		small_blade: false,
		axe: false,
	};
	shot.damage_number = 1.0;
	bed.post_hit(shot);
	bed.step();
	// 1 x 1 x (0.3) x 1.5 = 0.45 applied and all of it taken
	assert!((2.0 - bed.body(zombie).health - 0.45).abs() < 1e-6, "{:?}", bed.body(zombie));
	assert_eq!(bed.body(zombie).recent_hits, 0);
}

// spec H3, H7: the hit that empties the health kills: the zombie-hit event and then the zombie-dead event; a dead zombie takes no more hits.
#[test]
fn the_hit_that_empties_the_health_kills_and_the_dead_take_no_more() {
	let mut bed = Bed::new(SEED, None);
	let zombie = bed.place(request_at(20.5, 20.5, 0.05));
	let attacker = bed.player_at(19.5, 20.5);
	the_hit(&mut bed, zombie, attacker);
	assert_eq!(bed.fight(zombie), FightState::Dead);
	assert_eq!(bed.body(zombie).health, 0.0);
	let events = bed.take_events();
	assert!(matches!(events[0], FightEvent::ZombieHit { .. }));
	assert!(
		matches!(events[1], FightEvent::ZombieDied { zombie: z, killer } if z == zombie && killer == attacker)
	);
	the_hit(&mut bed, zombie, attacker);
	assert!(bed.take_events().is_empty());
}

// spec F2: a hit the client decided knocks down falls the zombie 1.17 s, it lies for a time in 0.97 to 3.10 s and gets up in 2.40 s.
#[test]
fn a_knocking_hit_falls_the_zombie_and_it_gets_up() {
	let mut bed = Bed::new(SEED, None);
	let zombie = bed.place(request_at(20.5, 20.5, 5.0));
	let attacker = bed.player_at(19.5, 20.5);
	let mut hit = bat_hit(zombie, attacker);
	hit.knocks_down = true;
	bed.post_hit(hit);
	let start = bed.runner.ticks();
	let mut changes: Vec<(u64, Option<&str>)> = Vec::new();
	for _ in 0..(10 * TICKS_PER_SECOND) {
		let name = bed.fight(zombie).reported_name();
		if changes.last().map(|(_, last)| *last) != Some(name) {
			changes.push((bed.runner.ticks() - start, name));
		}
		bed.step();
	}
	let names: Vec<_> = changes.iter().map(|(_, name)| *name).collect();
	assert_eq!(names[1..5], [Some("fall down"), Some("on ground"), Some("get up"), None]);
	let lying_ticks = changes[3].0 - changes[2].0;
	assert!((58..=187).contains(&lying_ticks), "lying 0.97 to 3.10 s: {changes:?}");
	assert_eq!(changes[4].0 - changes[3].0, 144);
}

// Taking every placed zombie away: they leave the world and the list, and a new one can be placed after (it is a new zombie of its own stream).
#[test]
fn zombies_can_be_taken_away_and_placed_again() {
	let mut bed = Bed::new(SEED, None);
	let first = bed.place(request_at(20.5, 20.5, 2.0));
	let second = bed.place(request_at(22.5, 20.5, 2.0));
	bed.runner.resources.write::<ZombiePlacements>().unwrap().request_removal_of_all();
	bed.run_ticks(2);
	assert!(bed.runner.world.get::<&ZombieBody>(first).is_err());
	assert!(bed.runner.world.get::<&ZombieBody>(second).is_err());
	assert!(bed.runner.resources.read::<ZombiePlacements>().unwrap().placed().is_empty());
	let again = bed.place(request_at(20.5, 20.5, 2.0));
	assert_eq!(bed.body(again).health, 2.0);
	assert_eq!(bed.runner.resources.read::<ZombiePlacements>().unwrap().placed(), [again]);
}

// The debug hit is the spec's first hit (a bat in both hands at level 0) with the damage number the tester gave: damage number 1 takes 0.0675.
#[test]
fn a_debug_hit_posts_the_numbers_it_was_given() {
	let mut bed = Bed::new(SEED, None);
	let zombie = bed.place(request_at(20.5, 20.5, 2.0));
	let attacker = bed.player_at(19.5, 20.5);
	bed.post_hit(
		DebugHit {
			damage_number: 1.0,
			knocks_down: false,
		}
		.report(zombie, attacker),
	);
	bed.step();
	assert!((2.0 - bed.body(zombie).health - 0.0675).abs() < 1e-6);
	assert_eq!(bed.fight(zombie).reported_name(), Some("stagger back"));
	bed.post_hit(
		DebugHit {
			damage_number: 1.0,
			knocks_down: true,
		}
		.report(zombie, attacker),
	);
	bed.run_ticks(60);
	assert!(matches!(bed.fight(zombie), FightState::Falling { .. }), "{:?}", bed.fight(zombie));
}

// player-collision PK10, PK11: a standing zombie is solid and pushable like a player (width 0.3); a lying or dead one is not solid.
#[test]
fn a_zombie_is_solid_while_it_stands_and_not_once_it_lies_or_dies() {
	let mut bed = Bed::new(SEED, None);
	let zombie = bed.place(request_at(20.5, 20.5, 2.0));
	let solid = |bed: &Bed| bed.runner.world.get::<&Separation>(zombie).unwrap().solid;
	assert_eq!(*bed.runner.world.get::<&Separation>(zombie).unwrap(), Separation::ZOMBIE);
	assert!(solid(&bed));
	let attacker = bed.player_at(19.5, 20.5);
	let mut hit = bat_hit(zombie, attacker);
	hit.knocks_down = true;
	bed.post_hit(hit);
	bed.run_ticks(5);
	assert!(!solid(&bed), "falling");
	bed.run_ticks(10 * TICKS_PER_SECOND);
	assert!(solid(&bed), "up again");
	let dying = bed.place(request_at(24.5, 20.5, 0.05));
	the_hit(&mut bed, dying, attacker);
	bed.run_ticks(2);
	assert!(!bed.runner.world.get::<&Separation>(dying).unwrap().solid, "dead");
}

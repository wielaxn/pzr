//! What a shoved zombie does: the slide and the fall by how it looked at the attacker (task WPN-10b; spec `sim/weapon-melee.md` "Measured on the stock: the shove, the
//! stomp, the knife close kill and the shove cells", "What the zombie does"; golden run `wpn4_shove-20261122T093305Z-40f267`). Updates are counted from the collision moment
//! of the shove; the hit reaches the zombie one update after it (D1571).

#[path = "../examples/shared/zombie_scenes.rs"]
mod scenes;

use pz_actors::HitReport;
use pz_actors::combat::hit_on_zombie::{HitKind, HitWeapon};
use pz_actors::placement::Facing;
use pz_entities::hecs::Entity;
use pz_zombies::headless::ZombieWorld as World;
use pz_zombies::{Fight, FightReports, FightState};
use scenes::*;

const SEED: u64 = 91;

fn bare_hands() -> HitWeapon {
	HitWeapon {
		kind: HitKind::Melee,
		two_handed: false,
		push_back: 0.5,
		small_blade: false,
		axe: false,
	}
}

/// A shove, its damage ignored, knocking the zombie down or not.
fn shove(
	zombie: Entity,
	attacker: Entity,
	knocks_down: bool,
) -> HitReport {
	HitReport {
		zombie,
		attacker,
		weapon: bare_hands(),
		weapon_level: 0,
		strength_level: 5,
		damage_number: 0.5,
		delta: 1.0,
		held_in_both_hands: false,
		remote: false,
		ignore_damage: true,
		damage_multiplier: 1.0,
		knocks_down,
	}
}

/// The ways the zombie faces: at the player (west), with its back turned (east) and across (south).
fn looking_at_the_player() -> Facing {
	Facing::along(-1.0, 0.0)
}

fn back_turned() -> Facing {
	Facing::along(1.0, 0.0)
}

fn across() -> Facing {
	Facing::along(0.0, 1.0)
}

/// A zombie at (30.5, 30.5) and the shoving player at (29.5, 30.5) west of it, the shove posted before the first step; returns the zombie and the places it has after
/// each step, as (east, south) from where it stood, and the fight states.
fn shoved(
	facing: Facing,
	knocks_down: bool,
	steps: usize,
) -> (Vec<(f64, f64)>, Vec<FightState>) {
	let mut world = World::fighting(arena(&[]), SEED);
	let zombie = zombie_at(&mut world, 30.5, 30.5, facing, 2, 2);
	let player = player_at(&mut world, 29.5, 30.5);
	world.step();
	world.runner.resources.write::<FightReports>().expect("the report queue").post_hit(shove(
		zombie,
		player,
		knocks_down,
	));
	let start = position(&world, zombie);
	let (mut places, mut states) = (Vec::new(), Vec::new());
	for _ in 0..steps {
		world.step();
		let now = position(&world, zombie);
		places.push((now.x - start.x, now.y - start.y));
		states.push(world.runner.world.get::<&Fight>(zombie).expect("a fight state").0);
	}
	(places, states)
}

fn along_aim(
	places: &[(f64, f64)],
	updates: usize,
) -> f64 {
	places[updates - 1].0
}

fn near(
	got: f64,
	expected: f64,
	what: &str,
) {
	assert!(
		(got - expected).abs() <= 0.1,
		"{what}: ours {got:.3}, the stock's {expected} (plus or minus 0.1)"
	);
}

// ledger: sim.combat.shove.001
// spec weapon-melee "What the zombie does", 326 plain shoves: a zombie that looked at the player slides along the aim line 0.15, 0.58 and 0.84 tiles 20, 40 and 80 updates
// after the collision moment; with its back turned 0.41 at 40 and 80 updates; across 0.46 and 0.56 (plus or minus 0.1).
#[test]
fn a_plain_shove_slides_the_zombie_by_the_stocks_profile() {
	let (places, states) = shoved(looking_at_the_player(), false, 90);
	for (updates, expected) in [(20, 0.15), (40, 0.58), (80, 0.84)] {
		near(
			along_aim(&places, updates),
			expected,
			&format!("looking at the player, {updates} updates"),
		);
	}
	assert!(places.iter().all(|(_, south)| south.abs() < 1e-9), "it goes along the aim line");
	assert!(matches!(states[0], FightState::StaggeredBack { .. }), "{:?}", states[0]);
	let (places, _) = shoved(back_turned(), false, 90);
	near(along_aim(&places, 40), 0.41, "back turned, 40 updates");
	near(along_aim(&places, 80), 0.41, "back turned, 80 updates");
	let (places, _) = shoved(across(), false, 90);
	near(along_aim(&places, 40), 0.46, "across, 40 updates");
	near(along_aim(&places, 80), 0.56, "across, 80 updates");
}

// ledger: sim.combat.shove.001
// spec weapon-melee, 274 critical shoves at a zombie looking at the player: the knocked-down zombie slid 0.11, 0.45 and 1.43 tiles at 20, 40 and 80 updates; with its back turned
// 0.34, 0.73 and 0.77; across it stays along the aim line and goes 0.29 sideways.
#[test]
fn a_knock_down_slides_the_zombie_as_its_fall_plays() {
	let (places, _) = shoved(looking_at_the_player(), true, 90);
	for (updates, expected) in [(20, 0.11), (40, 0.45), (80, 1.43)] {
		near(
			along_aim(&places, updates),
			expected,
			&format!("looking at the player, {updates} updates"),
		);
	}
	let (places, _) = shoved(back_turned(), true, 90);
	for (updates, expected) in [(20, 0.34), (40, 0.73), (80, 0.77)] {
		near(along_aim(&places, updates), expected, &format!("back turned, {updates} updates"));
	}
	let (places, _) = shoved(across(), true, 90);
	near(along_aim(&places, 80), 0.0, "across, along the aim line");
	near(places[79].1.abs(), 0.29, "across, sideways");
}

/// The first update (counted from the collision moment) in which the zombie lies on the floor.
fn on_the_floor_at(states: &[FightState]) -> usize {
	// the first step is update 1 after the hit was posted, which is update 2 counted from the collision moment (D1571)
	states
		.iter()
		.position(|state| matches!(state, FightState::Lying { .. }))
		.map(|index| index + 1)
		.expect("the zombie lies down")
}

// ledger: sim.combat.shove.001
// spec weapon-melee: a critical shove knocks the zombie down and it is on the floor 65 updates after the collision moment looking at the player (64 to 65), 75 with its back
// turned (72 to 76) and 85 across (78 to 85); a plain shove staggers it for 41 updates, from update 2 to 43.
#[test]
fn a_knocked_down_zombie_is_on_the_floor_when_the_stock_s_is_by_the_way_it_looked() {
	for (facing, expected, range) in [
		(looking_at_the_player(), 65, 64..=65),
		(back_turned(), 75, 72..=76),
		(across(), 85, 78..=85),
	] {
		let (_, states) = shoved(facing, true, 130);
		assert!(matches!(states[0], FightState::Falling { .. }), "{:?}", states[0]);
		let at = on_the_floor_at(&states);
		assert!(
			range.contains(&at),
			"on the floor at update {at}, the stock's {expected} ({range:?})"
		);
	}
	let (_, states) = shoved(looking_at_the_player(), false, 60);
	let staggering =
		states.iter().filter(|state| matches!(state, FightState::StaggeredBack { .. })).count();
	assert!((40..=42).contains(&staggering), "{staggering} updates of stagger");
}

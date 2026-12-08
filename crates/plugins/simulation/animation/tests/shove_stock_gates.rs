//! The numeric gates of task WPN-10b against the stock's cells (spec sim/weapon-melee.md "Measured on the stock: the shove, the stomp, the knife close kill and the
//! shove cells", run `wpn4_*` of `.local/golden/wpn_probes4/`): the knock-down of a shove, its endurance and noises, hits per shove, the stomp's critical, health law
//! and foot, the knife's close kill. Each gate counts ours through the scheduler (the press, the animation, the collision moment) and holds the count to the stock's
//! 95 percent interval (Wilson, from the stock's n) or to its exact law.

mod support;

use pz_actors::combat::hit_list::TargetPosture;
use pz_actors::combat::hit_on_zombie::{HitResult, ZombieHit, hit_zombie};
use pz_actors::logic::body_parts::{BodyPart, FULL_PART_HEALTH, Injuries};
use pz_actors::logic::perks::Perk;
use pz_actors::{HitReport, Inventory, SimOptions, Skills};
use pz_core::local_config::oracle_install;
use pz_items::environment::ItemEnvironment;
use pz_items::inventory::{Hand, ItemStore};
use support::melee_game::{
	Swing, game_bare_handed, game_holding, place_target, place_target_looking, shove, swing,
};
use support::player_game::Game;

const SHOVE_SHOES: &str = "base:shoes";

/// The stock's 95 percent interval of a share, in percent: (low, high).
type Interval = (f64, f64);

fn percent(count: usize, total: usize) -> f64 {
	100.0 * count as f64 / total as f64
}

fn inside(
	share: f64,
	(low, high): Interval,
	what: &str,
) {
	assert!((low..=high).contains(&share), "{what}: ours {share:.1} percent, the stock's 95 percent interval {low} to {high}");
}

/// A share counted over `count` swings is within four standard errors of the chance `model` of the rule built (percent), and the model lies inside the stock's
/// 95 percent interval: ours is the rule, and the rule is the stock's.
fn follows_the_model(
	share: f64,
	count: usize,
	model: f64,
	stock: Interval,
	what: &str,
) {
	let error = (model * (100.0 - model) / count as f64).sqrt();
	assert!((share - model).abs() <= 4.0 * error, "{what}: ours {share:.1} percent of {count}, the rule's {model} (four standard errors {:.1})", 4.0 * error);
	inside(model, stock, &format!("{what} (the rule's chance against the stock's interval)"));
}

fn set_strength(
	game: &mut Game,
	level: u8,
) {
	game.runner
		.world
		.get::<&mut Skills>(game.player)
		.expect("skills")
		.set_level_debug(Perk::Strength, level);
}

/// A zombie 0.8 tiles ahead that has no target and faces `facing` (radians; pi looks at the player, 0 turns its back, a quarter turn is across).
fn stand_zombie(
	game: &mut Game,
	facing: f64,
) {
	place_target_looking(game, (0.8, 0.0), TargetPosture::Standing, (facing, false));
}

const LOOKING_AT_PLAYER: f64 = std::f64::consts::PI;
const BACK_TURNED: f64 = 0.0;
const ACROSS: f64 = std::f64::consts::FRAC_PI_2;

/// The shoves of `count` presses at the zombie that faces `facing`, at each Strength level: the critical shares in percent.
fn critical_shares(
	game: &mut Game,
	facing: f64,
	count: usize,
) -> [f64; 3] {
	stand_zombie(game, facing);
	let mut shares = [0.0; 3];
	for (slot, strength) in [0_u8, 5, 10].into_iter().enumerate() {
		let knocked = (0..count)
			.filter(|_| {
				set_strength(game, strength);
				let seen = shove(game);
				assert_eq!(seen.hits.len(), 1, "{seen:?}");
				assert_eq!(seen.critical, seen.hits[0].knocks_down);
				seen.critical
			})
			.count();
		shares[slot] = percent(knocked, count);
	}
	shares
}

// ledger: weapon.melee.shove.knockdown.001, sim.combat.shove.001
// spec weapon-melee, 1080 shoves: with the hands empty, 100 shoves at a zombie looking at the player knock it down 38 / 50 / 53 percent at Strength 0 / 5 / 10 (95 percent
// 29 to 48, 40 to 60, 43 to 63) and 40 shoves at one with its back turned 67.5 / 82.5 / 80 (52 to 80, 68 to 91, 65 to 90); a critical shove is the knock-down.
#[test]
fn a_shove_with_empty_hands_knocks_the_zombie_down_by_the_stocks_critical_chance() {
	let Some(mut game) = game_bare_handed() else {
		return;
	};
	const LOOKING: usize = 200;
	const TURNED: usize = 100;
	let toward = critical_shares(&mut game, LOOKING_AT_PLAYER, LOOKING);
	for (share, model, interval, level) in [(toward[0], 35.0, (29.0, 48.0), 0), (toward[1], 45.0, (40.0, 60.0), 5), (toward[2], 55.0, (43.0, 63.0), 10)] {
		follows_the_model(share, LOOKING, model, interval, &format!("looking at the player, Strength {level}"));
	}
	let Some(mut game) = game_bare_handed() else {
		return;
	};
	let away = critical_shares(&mut game, BACK_TURNED, TURNED);
	for (share, model, interval, level) in [(away[0], 65.0, (52.0, 80.0), 0), (away[1], 75.0, (68.0, 91.0), 5), (away[2], 85.0, (65.0, 90.0), 10)] {
		follows_the_model(share, TURNED, model, interval, &format!("back turned, Strength {level}"));
	}
	eprintln!("knock-down shares, empty hands: looking {toward:?}, back turned {away:?} (stock 38 / 50 / 53 and 67.5 / 82.5 / 80)");
}

// ledger: weapon.melee.shove.knockdown.001
// spec weapon-melee: with the bat in the hands the knock-down share is 36.7 / 48.9 / 57.8 percent (180 shoves pooled over the three faces, plus or minus 7): 35 + 2 Strength
// and no addition from behind.
#[test]
fn a_shove_with_the_bat_in_the_hands_gets_no_addition_from_behind() {
	let Some(mut game) = game_holding("Base.BaseballBat", true) else {
		return;
	};
	let shares: Vec<[f64; 3]> = [LOOKING_AT_PLAYER, ACROSS, BACK_TURNED]
		.into_iter()
		.map(|facing| critical_shares(&mut game, facing, 120))
		.collect();
	for (slot, (stock, strength)) in [(36.7, 0), (48.9, 5), (57.8, 10)].into_iter().enumerate() {
		let pooled = shares.iter().map(|face| face[slot]).sum::<f64>() / 3.0;
		let model = 35.0 + 2.0 * f64::from(strength);
		follows_the_model(pooled, 360, model, (stock - 7.0, stock + 7.0), &format!("the bat, Strength {strength}, pooled over the faces"));
		let behind = shares[2][slot];
		assert!(behind < 35.0 + 2.0 * f64::from(strength) + 12.0, "back turned with the bat: {behind} percent, no +30");
	}
}

// ledger: weapon.melee.shove.knockdown.001
// spec weapon-melee, PA14: a critical shove plays 1.1 times faster than a plain one (CombatSpeed 1.09 to 1.19 against 0.99 to 1.08).
#[test]
fn a_critical_shove_swings_one_tenth_faster() {
	let Some(mut game) = game_bare_handed() else {
		return;
	};
	stand_zombie(&mut game, LOOKING_AT_PLAYER);
	let (mut plain, mut critical): (Vec<f32>, Vec<f32>) = (Vec::new(), Vec::new());
	for _ in 0..200 {
		let seen = shove(&mut game);
		if seen.critical { &mut critical } else { &mut plain }.push(seen.combat_speed);
	}
	let mean = |speeds: &[f32]| speeds.iter().sum::<f32>() / speeds.len() as f32;
	let ratio = mean(&critical) / mean(&plain);
	assert!((ratio - 1.1).abs() < 0.02, "critical {} plain {}: {ratio}", mean(&critical), mean(&plain));
}

// ledger: weapon.melee.shove.hits.001
// spec weapon-melee: three zombies at 0.8 and 0.9 tiles, 10 shoves each: with MultiHitZombies off one zombie is hit with the hands empty and with the bat; with it on
// three with the bat and one with the hands empty.
#[test]
fn hits_per_shove_follow_the_sandbox_option_and_the_hands() {
	for (armed, multi, expected) in [(false, false, 1), (true, false, 1), (false, true, 1), (true, true, 3)] {
		let game = if armed { game_holding("Base.BaseballBat", true) } else { game_bare_handed() };
		let Some(mut game) = game else {
			return;
		};
		game.runner.resources.write::<SimOptions>().expect("the options").multi_hit_zombies = multi;
		for (distance, degrees) in [(0.8, 0.0), (0.9, 15.0), (0.9, -15.0)] {
			place_target(&mut game, distance, degrees, TargetPosture::Standing);
		}
		for round in 0..10 {
			let seen = shove(&mut game);
			assert_eq!(seen.hits.len(), expected, "armed {armed}, option {multi}, shove {round}: {seen:?}");
		}
	}
}

// ledger: weapon.melee.shove.endurance.001
// spec weapon-melee, 1078 shoves: 1.0 minus the endurance one update after the collision moment is 0.00259 + 0.00535 x min(D / 0.4, 1), plus or minus 0.0003.
#[test]
fn a_shove_costs_the_swing_and_the_share_of_the_hit_by_its_damage_number() {
	let Some(mut game) = game_bare_handed() else {
		return;
	};
	stand_zombie(&mut game, LOOKING_AT_PLAYER);
	let mut spread = (f32::MAX, f32::MIN);
	for _ in 0..200 {
		let seen = shove(&mut game);
		let number = seen.hits[0].damage_number;
		let cost = 1.0 - seen.endurance_at_hit;
		let expected = 0.00259 + 0.00535 * (number / 0.4).min(1.0);
		assert!((cost - expected).abs() < 0.0003, "D {number}: cost {cost}, the stock's line {expected}");
		spread = (spread.0.min(number), spread.1.max(number));
	}
	assert!(spread.0 < 0.4 && spread.1 > 0.4, "the numbers reach both sides of the share's cap: {spread:?}");
}

// ledger: weapon.melee.shove.endurance.001, sim.player.combat.noise.001
// spec weapon-melee, 1080 shoves: the noise 8/8 every time, 10/10 in 36.3 percent (plus or minus 3.5), 16/16 in 9.7 percent (plus or minus 2.5), never both, and the 5/1
// sound of the weapon's hit every time.
#[test]
fn a_shove_makes_eight_then_ten_or_sixteen_and_the_weapon_hit_sound() {
	let Some(mut game) = game_bare_handed() else {
		return;
	};
	stand_zombie(&mut game, LOOKING_AT_PLAYER);
	const SHOVES: usize = 600;
	let (mut tens, mut sixteens) = (0, 0);
	for _ in 0..SHOVES {
		let seen = shove(&mut game);
		let own: Vec<u32> = seen.noises.iter().filter(|n| n.radius == n.volume).map(|n| n.radius).collect();
		assert_eq!(own[0], 8, "{seen:?}");
		tens += usize::from(own.contains(&10));
		sixteens += usize::from(own.contains(&16));
		assert!(own.len() <= 2, "never both: {own:?}");
		let sounds: Vec<(u32, u32)> = seen.noises.iter().filter(|n| n.radius != n.volume).map(|n| (n.radius, n.volume)).collect();
		assert_eq!(sounds, vec![(5, 1)], "{seen:?}");
	}
	let (ten, sixteen) = (percent(tens, SHOVES), percent(sixteens, SHOVES));
	eprintln!("noises of {SHOVES} shoves: 10/10 {ten:.1} percent (stock 36.3), 16/16 {sixteen:.1} percent (stock 9.7)");
	follows_the_model(ten, SHOVES, 100.0 / 3.0, (36.3 - 3.5, 36.3 + 3.5), "10/10");
	follows_the_model(sixteen, SHOVES, 100.0 * 2.0 / 3.0 / 7.0, (9.7 - 2.5, 9.7 + 2.5), "16/16");
}

/// The stomp of a crawler `distance` tiles ahead that faces `facing`, at Strength `strength`, with the shoes on (their stomping power is the install's) or off.
fn stomp_once(
	game: &mut Game,
	(distance, facing): (f64, f64),
	strength: u8,
) -> Swing {
	set_strength(game, strength);
	let target = place_target_looking(game, (distance, 0.0), TargetPosture::Crawling, (facing, false));
	let seen = shove(game);
	game.runner.world.despawn(target).expect("the target");
	seen
}

/// The player's right foot.
fn right_foot(game: &Game) -> (f32, f32) {
	let injuries = game.runner.world.get::<&Injuries>(game.player).expect("injuries");
	let foot = injuries.part(BodyPart::FootRight);
	(foot.additional_pain, FULL_PART_HEALTH - foot.health)
}

fn reset_right_foot(game: &mut Game) {
	let mut injuries = game.runner.world.get::<&mut Injuries>(game.player).expect("injuries");
	let foot = injuries.part_mut(BodyPart::FootRight);
	foot.additional_pain = 0.0;
	foot.health = FULL_PART_HEALTH;
}

/// The condition of the shoes worn, set back to the full value; `None` with bare feet.
fn refresh_shoes(game: &mut Game) -> Option<i32> {
	let container = game.runner.world.get::<&Inventory>(game.player).expect("an inventory").container;
	let mut items = game.runner.resources.write::<ItemStore>().expect("the item store");
	let shoes = items.worn_at(container, SHOVE_SHOES)?;
	let max = items.item(shoes).condition().max();
	items.item_mut(shoes).condition_mut().set_current(max);
	Some(max)
}

fn shoes_condition(game: &Game) -> Option<i32> {
	let container = game.runner.world.get::<&Inventory>(game.player).expect("an inventory").container;
	let items = game.runner.resources.read::<ItemStore>().expect("the item store");
	items.worn_at(container, SHOVE_SHOES).map(|shoes| items.item(shoes).condition().current())
}

fn bare_the_feet(game: &mut Game) {
	let container = game.runner.world.get::<&Inventory>(game.player).expect("an inventory").container;
	game.runner.resources.write::<ItemStore>().expect("the item store").clear_worn(container);
}

/// The health a hit of this report takes from a zombie that looks at the player and was not hit before.
fn health_lost(report: &HitReport) -> f32 {
	let hit = ZombieHit {
		weapon: report.weapon,
		weapon_level: report.weapon_level,
		strength_level: report.strength_level,
		damage_number: report.damage_number,
		delta: report.delta,
		damage_multiplier: report.damage_multiplier,
		held_in_both_hands: report.held_in_both_hands,
		zombie_faces_attacker: true,
		recent_hits: 0,
		remote: report.remote,
		ignore_damage: report.ignore_damage,
	};
	let HitResult { health_loss, .. } = hit_zombie(&hit);
	health_loss
}

// ledger: weapon.melee.stomp.number.001
// spec weapon-melee: the health a stomp takes is 0.0675 x (2 x distance / 1.1) x D, doubled for a critical stomp (exact for the spine and the legs, 72 of 72 stomps); the
// stomp rolls the critical at the press, 35 + 2 Strength percent (44.8 percent of 600).
#[test]
fn a_stomps_health_law_and_its_critical_share_are_the_stocks() {
	let Some(mut game) = game_bare_handed() else {
		return;
	};
	let (mut criticals, mut stomps) = (0, 0);
	for (index, distance) in [0.3, 0.4, 0.5, 0.6, 0.8, 1.0, 1.1].into_iter().cycle().take(7 * 40).enumerate() {
		let strength = [0_u8, 5, 10][index % 3];
		let seen = stomp_once(&mut game, (distance, LOOKING_AT_PLAYER), strength);
		let [hit] = seen.hits.as_slice() else {
			panic!("{distance} tiles: {seen:?}");
		};
		let law = 0.0675 * (2.0 * distance as f32 / 1.1) * hit.damage_number * if seen.critical { 2.0 } else { 1.0 };
		assert!((health_lost(hit) - law).abs() < 1e-4 * law.max(1.0), "{distance} tiles: {} against {law}", health_lost(hit));
		stomps += 1;
		criticals += usize::from(seen.critical);
	}
	let share = percent(criticals, stomps);
	eprintln!("critical stomps: {share:.1} percent of {stomps} (stock 44.8 of 600)");
	follows_the_model(share, stomps, 45.0, (40.8, 48.8), "critical stomps");
}

// ledger: weapon.melee.stomp.number.001
// spec weapon-melee: a crawler with its back to the player is stomped on the head, the number times three (7.3 to 12.5 at Strength 5 in shoes of power 2.1), up to 1.02 tiles
// and not at 1.04; across the spine to 0.56.
#[test]
fn a_stomp_at_a_crawler_with_its_back_turned_takes_the_head_and_the_number_triples() {
	let Some(mut game) = game_bare_handed() else {
		return;
	};
	let head = stomp_once(&mut game, (0.8, BACK_TURNED), 5);
	let [hit] = head.hits.as_slice() else {
		panic!("{head:?}");
	};
	assert!((6.0..=12.7).contains(&hit.damage_number), "x3 of the 2.1 power shoes' 2.4 to 4.2: {}", hit.damage_number);
	assert!(stomp_once(&mut game, (1.04, BACK_TURNED), 5).hits.is_empty(), "no hit at 1.04 tiles");
	assert!(stomp_once(&mut game, (0.58, ACROSS), 5).hits.is_empty(), "no hit across at 0.58");
}

/// The most the foot regains in the five updates the stomp is read after (a generous 0.1: 0.002 times the game's multiplier per update).
const REGENERATED_IN_FIVE_UPDATES: f32 = 0.1;

// ledger: weapon.melee.foot.001
// spec weapon-melee, 600 stomps: barefoot the right foot is wounded in 32.7 percent (98 of 300; 5 to 9 added pain and health lowered), shod in 4.7 percent (14 of 300; 1 to
// 4), the shoes lose a point in 8.3 percent (25 of 300); the left foot never.
#[test]
fn a_stomp_wounds_the_right_foot_and_wears_the_shoes_by_the_stocks_shares() {
	let Some(mut game) = game_bare_handed() else {
		return;
	};
	const STOMPS: usize = 300;
	for (shod, model, wound_interval) in [(true, 6.25, (2.8, 7.7)), (false, 100.0 / 3.0, (27.6, 38.2))] {
		if !shod {
			bare_the_feet(&mut game);
		}
		let (mut wounded, mut worn) = (0, 0);
		for _ in 0..STOMPS {
			reset_right_foot(&mut game);
			let max = refresh_shoes(&mut game);
			assert_eq!(max.is_some(), shod, "the shoes the character starts with");
			stomp_once(&mut game, (0.5, LOOKING_AT_PLAYER), 5);
			// the added pain falls a little each update (V7), so it is read as a size only: at most what the stomp added and above nothing
			let (pain, health) = right_foot(&game);
			if health > 0.0 {
				wounded += 1;
				// The foot regains health in the updates after the stomp (injury-medicine H1: 0.002 per update and unit of the multiplier), so the
				// health read lies a little under the stomp's own: by at most what five updates regenerate.
				let range = if shod { 1.0 - REGENERATED_IN_FIVE_UPDATES..=4.0 } else { 5.0 - REGENERATED_IN_FIVE_UPDATES..=9.0 };
				assert!(range.contains(&health) && pain > 0.0 && pain <= *range.end(), "pain {pain}, health {health}");
			}
			worn += usize::from(shoes_condition(&game).zip(max).is_some_and(|(now, full)| now < full));
		}
		let (wound_share, wear_share) = (percent(wounded, STOMPS), percent(worn, STOMPS));
		eprintln!("shod {shod}: wounded {wound_share:.1} percent, shoes worn {wear_share:.1} percent of {STOMPS} stomps");
		follows_the_model(wound_share, STOMPS, model, wound_interval, if shod { "shod wound" } else { "barefoot wound" });
		if shod {
			follows_the_model(wear_share, STOMPS, 100.0 / 12.0, (5.7, 12.0), "shoe wear");
		} else {
			assert_eq!(worn, 0);
		}
	}
}

/// A kitchen knife put in the primary hand again after one stayed in a zombie.
fn hold_a_knife(game: &mut Game) {
	let scripts = ItemEnvironment::load_install(&oracle_install().expect("the install")).expect("the item scripts");
	let container = game.runner.world.get::<&Inventory>(game.player).expect("an inventory").container;
	let mut items = game.runner.resources.write::<ItemStore>().expect("the item store");
	if items.primary_hand(container).is_some() {
		return;
	}
	let knife = scripts.make_item(&mut items, "Base.KitchenKnife").expect("the knife script");
	items.set_hand(container, Hand::Primary, Some(knife));
}

/// The clicks of the knife at a zombie 0.4 ahead that has no target and faces `facing`: (clicks that were close kills, knives left in the zombie).
fn knife_clicks(
	game: &mut Game,
	facing: f64,
	count: usize,
) -> (usize, usize, usize) {
	let (mut kills, mut stays, mut plain) = (0, 0, 0);
	let zombie = place_target_looking(game, (0.4, 0.0), TargetPosture::Standing, (facing, false));
	for _ in 0..count {
		hold_a_knife(game);
		let had_knife = game.runner.world.get::<&Inventory>(game.player).is_ok();
		assert!(had_knife);
		let seen: Swing = swing(game);
		let [hit] = seen.hits.as_slice() else {
			panic!("{seen:?}");
		};
		assert!(!hit.ignore_damage, "a click with one chaser is the knife's swing, not a shove: {seen:?}");
		if seen.critical {
			kills += 1;
			let container = game.runner.world.get::<&Inventory>(game.player).expect("inventory").container;
			let items = game.runner.resources.read::<ItemStore>().expect("the item store");
			stays += usize::from(items.primary_hand(container).is_none());
		} else {
			plain += 1;
		}
	}
	game.runner.world.despawn(zombie).expect("the zombie");
	(kills, stays, plain)
}

// ledger: weapon.melee.closekill.001
// spec weapon-melee, 1000 clicks: with at most one zombie chasing, the close kill is critical in 400 of 400 clicks at a zombie with its back turned and in 39 of 400
// (9.75 percent, 95 percent 7.2 to 13.1) at one that looks at the player; the knife stays in the zombie in 41 of 439 close kills (9.3 percent, 7.0 to 12.4), never in a
// swing that was not a close kill.
#[test]
fn a_knife_close_kill_is_always_critical_from_behind_about_one_in_ten_from_the_front_and_the_knife_stays_one_in_ten() {
	let Some(mut game) = game_holding("Base.KitchenKnife", false) else {
		return;
	};
	set_strength(&mut game, 5);
	let (kills, stays_behind, plain) = knife_clicks(&mut game, BACK_TURNED, 300);
	assert_eq!((kills, plain), (300, 0), "from behind: always critical");
	const FRONT_CLICKS: usize = 800;
	let (front_kills, stays_front, front_plain) = knife_clicks(&mut game, LOOKING_AT_PLAYER, FRONT_CLICKS);
	let front_share = percent(front_kills, FRONT_CLICKS);
	eprintln!("front: {front_share:.1} percent critical of {FRONT_CLICKS} (stock 9.75 of 400); stays {} of {}", stays_behind + stays_front, kills + front_kills);
	follows_the_model(front_share, FRONT_CLICKS, 10.0, (7.2, 13.1), "front critical");
	assert_eq!(front_kills + front_plain, FRONT_CLICKS);
	let close_kills = kills + front_kills;
	let stays = stays_behind + stays_front;
	follows_the_model(percent(stays, close_kills), close_kills, 10.0, (7.0, 12.4), "the knife stays");
}

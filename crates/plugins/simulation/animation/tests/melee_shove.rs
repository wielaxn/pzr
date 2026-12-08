//! The shove, the stomp and the knife's close kill through the scheduler on the install's animation data (task WPN-10; player-combat PA1, PA3, PA12, PA13,
//! PA18, PA20; weapon-melee WM3, WM7 (e), WM10, WM16; combat-hit H3, H5). The stock numbers are the golden `wpn2_melee-20261118T072027Z-6dfbca`
//! (`.local/golden/wpn_probes2/`): the shove key hits 0.4 to 1.3 tiles ahead and 0 to 40 degrees, a stomp at a crawler 0.5 and 0.8 tiles ahead, the delay of
//! a shove is 8 and of a stomp 5.

mod support;

use pz_actors::combat::hit_list::TargetPosture;
use pz_actors::logic::perks::Perk;
use pz_actors::{AttackReport, Inventory, SimOptions, Skills};
use pz_items::inventory::ItemStore;
use support::melee_game::{
	GENERIC_OUTFIT, Swing, dress_target, game_bare_handed, game_holding, melee_delay, place_target,
	place_target_looking, shove, struck_of, swing, zombie_dressing,
};

/// The delay the shove and the stomp nodes leave (WM3, WM5): the stock's 8 and 5.
const SHOVE_DELAY: f32 = 8.0;
const STOMP_DELAY: f32 = 5.0;

/// The noises of the hit itself (radius and volume the same number), in order.
fn hit_radii(seen: &Swing) -> Vec<u32> {
	seen.noises
		.iter()
		.filter(|noise| noise.radius == noise.volume)
		.map(|noise| noise.radius)
		.collect()
}

/// The sounds the weapon's hit makes, as (radius, volume).
fn hit_sounds(seen: &Swing) -> Vec<(u32, u32)> {
	seen.noises
		.iter()
		.filter(|noise| noise.radius != noise.volume)
		.map(|noise| (noise.radius, noise.volume))
		.collect()
}

fn bare_hands_reports(seen: &Swing) -> usize {
	seen.reports
		.iter()
		.filter(|report| {
			matches!(
				report,
				AttackReport::Started { bare_hands: true, .. }
					| AttackReport::HitPoint { bare_hands: true, .. }
					| AttackReport::ZombieHit { bare_hands: true, .. }
					| AttackReport::CharacterHit { bare_hands: true, .. }
					| AttackReport::Finished { bare_hands: true, .. }
			)
		})
		.count()
}

// ledger: sim.combat.shove.001, weapon.melee.state.001
// spec player-combat PA1, PA12; combat-hit H3, H5; weapon-melee WM16: the shove key pushes the zombie in front with the bare hands whatever the hands hold:
// the hit's damage is ignored, the weapon of every event is the bare hands, no experience event follows and the Strength it trains is the survivor's.
#[test]
fn the_shove_key_asks_for_a_hit_whose_damage_is_ignored_with_the_bare_hands() {
	let Some(mut game) = game_holding("Base.BaseballBat", true) else {
		return;
	};
	place_target(&mut game, 0.8, 0.0, TargetPosture::Standing);
	let seen = shove(&mut game);
	assert!(seen.started && seen.shoves && !seen.stomps, "{seen:?}");
	assert_eq!(seen.hits.len(), 1, "{seen:?}");
	let hit = &seen.hits[0];
	assert!(hit.ignore_damage && !hit.remote && hit.knocks_down == seen.critical, "{hit:?}");
	assert_eq!(hit.weapon_level, 0);
	assert_eq!(hit.damage_multiplier, 1.0);
	assert_eq!(hit.weapon.push_back, 0.5, "the bare hands' push-back, not the bat's");
	assert!(!hit.weapon.two_handed);
	let struck = struck_of(&seen).expect("the report tells the Lua what came of it");
	assert!(struck.bare_hands && !struck.experience && struck.trains_strength);
	// the roll of the bare hands (0.2 to 0.4) doubled for the first target
	assert!((0.2..=1.2).contains(&hit.damage_number), "{hit:?}");
	assert!(bare_hands_reports(&seen) >= 4, "{:?}", seen.reports);
	assert_eq!(seen.noises.first().map(|noise| noise.radius), Some(8), "{seen:?}");
	assert_eq!(hit_sounds(&seen), vec![(5, 1)], "the weapon's hit sound too: {seen:?}");
	assert!(seen.endurance_at_hit < 1.0, "a shove costs endurance: {seen:?}");
	assert!(seen.nodes.contains("Shove"), "the shove node plays: {}", seen.nodes);
}

// ledger: weapon.melee.delay.001
// spec weapon-melee WM3, WM5; measured: the melee delay after a shove is 8.
#[test]
fn the_delay_after_a_shove_is_eight_and_after_a_stomp_five() {
	let Some(mut game) = game_holding("Base.BaseballBat", true) else {
		return;
	};
	place_target(&mut game, 0.8, 0.0, TargetPosture::Standing);
	let mut highest = 0.0_f32;
	support::melee_game::press_shove(&mut game);
	for _ in 0..120 {
		game.tick();
		highest = highest.max(melee_delay(&game));
	}
	assert_eq!(highest, SHOVE_DELAY);
	let Some(mut game) = game_bare_handed() else {
		return;
	};
	place_target(&mut game, 0.5, 0.0, TargetPosture::Crawling);
	let mut highest = 0.0_f32;
	support::melee_game::press_shove(&mut game);
	for _ in 0..120 {
		game.tick();
		highest = highest.max(melee_delay(&game));
	}
	assert_eq!(highest, STOMP_DELAY);
}

// ledger: weapon.melee.reach.001
// spec weapon-melee "Reach, and which clicks become shoves": the shove key hits from 0.4 to 1.3 tiles ahead and not at 1.6; 0 to 40 degrees and not at 80.
#[test]
fn the_shove_key_reaches_the_stocks_distances_and_angles() {
	let mut wrong = Vec::new();
	let cells = [
		(0.4, 0.0, true),
		(0.8, 0.0, true),
		(1.3, 0.0, true),
		(1.6, 0.0, false),
		(0.8, 40.0, true),
		(0.8, 80.0, false),
	];
	for (distance, degrees, expected) in cells {
		let Some(mut game) = game_holding("Base.Hammer", false) else {
			return;
		};
		place_target(&mut game, distance, degrees, TargetPosture::Standing);
		let seen = shove(&mut game);
		if seen.hits.is_empty() == expected {
			wrong.push(format!("{distance} tiles at {degrees} degrees: stock {expected}, ours {}", !seen.hits.is_empty()));
		}
	}
	assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// ledger: sim.player.combat.order.001
// spec player-combat PA13, weapon-melee "hits per shove": with the sandbox option MultiHitZombies on, a shove with a weapon in the hands hits up to three zombies and
// with the hands empty one; with the option off (the default) one in both cases (10 shoves at three zombies each, stock); with nothing in the hands a click is a shove.
#[test]
fn a_shove_hits_three_zombies_with_a_weapon_in_the_hands_and_one_with_nothing() {
	let Some(mut armed) = game_holding("Base.Hammer", false) else {
		return;
	};
	let Some(mut bare) = game_bare_handed() else {
		return;
	};
	for game in [&mut armed, &mut bare] {
		game.runner.resources.write::<SimOptions>().expect("the options").multi_hit_zombies = true;
		for (distance, degrees) in [(0.8, 0.0), (1.0, 10.0), (0.9, -10.0), (1.1, 20.0)] {
			place_target(game, distance, degrees, TargetPosture::Standing);
		}
	}
	assert_eq!(shove(&mut armed).hits.len(), 3);
	assert_eq!(shove(&mut bare).hits.len(), 1);
	for game in [&mut armed, &mut bare] {
		game.runner.resources.write::<SimOptions>().expect("the options").multi_hit_zombies = false;
	}
	let single = shove(&mut armed);
	assert_eq!(single.hits.len(), 1, "the option off: one zombie with a weapon in the hands too: {single:?}");
	// with the hands empty a click is a shove too (PA3)
	let clicked = swing(&mut bare);
	assert!(clicked.started && clicked.shoves, "{clicked:?}");
	assert_eq!(clicked.hits.len(), 1);
}

/// The stomping power of the shoes the player wears, or none when the feet are bare; with `bare`, the shoes are taken off first.
fn shoes_of(game: &mut support::player_game::Game, bare: bool) -> Option<f32> {
	let container = game.runner.world.get::<&Inventory>(game.player).expect("an inventory").container;
	let mut items = game.runner.resources.write::<ItemStore>().expect("the item store");
	if bare {
		items.clear_worn(container);
	}
	items.worn_at(container, "base:shoes").map(|shoes| items.item(shoes).facts().stomp_power())
}

// ledger: sim.combat.shove.001, weapon.melee.xp.001
// spec player-combat PA3 2, PA18, PA20; weapon-melee WM3, WM7 (e), WM16: the shove key at a crawler within 0.6 tiles is a stomp: its own node, a number drawn
// 0.7 to 1.0 plus 0.2 a Strength level times the shoes' stomping power (half with bare feet), the hit not ignored, the experience event with the bare hands,
// a noise of 8 then always 10.
#[test]
fn the_shove_key_at_a_crawler_is_a_stomp_with_its_own_number_and_noise() {
	for (distance, bare) in [(0.5, false), (0.8, false), (0.5, true)] {
		let Some(mut game) = game_holding("Base.BaseballBat", true) else {
			return;
		};
		let power = shoes_of(&mut game, bare).unwrap_or(0.5);
		place_target(&mut game, distance, 0.0, TargetPosture::Crawling);
		let seen = shove(&mut game);
		assert!(seen.started && seen.shoves && seen.stomps, "{distance}: {seen:?}");
		assert!(seen.nodes.contains("Stomp"), "{distance}: {}", seen.nodes);
		assert_eq!(seen.hits.len(), 1, "{distance}: {seen:?}");
		let hit = &seen.hits[0];
		assert!(!hit.ignore_damage && hit.damage_multiplier == if seen.critical { 2.0 } else { 1.0 }, "{hit:?}");
		let strength = f32::from(hit.strength_level);
		// looking at the player the spine is touched to 0.5 tiles and the legs (a twentieth of the number) beyond
		let bone = if distance <= 0.5 { 1.0 } else { 0.05 };
		let (least, most) = (bone * power * (0.7 + 0.2 * strength), bone * power * (1.0 + 0.2 * strength));
		assert!(
			(least - 1e-4..=most + 1e-4).contains(&hit.damage_number),
			"{distance}: stomp number {} outside {least} to {most} (shoes {power}, bare {bare})",
			hit.damage_number
		);
		let struck = struck_of(&seen).expect("the report tells the Lua what came of it");
		assert!(struck.bare_hands && struck.experience && struck.maintenance.is_none(), "{struck:?}");
		assert_eq!(hit_radii(&seen), vec![8, 10], "{distance}: a stomp makes 8 and then always 10");
		assert_eq!(hit_sounds(&seen), vec![(5, 1)], "{distance}");
	}
}

// spec player-combat PA3 2, PA10, weapon-melee "The stomp's reach and the bone it touches": a crawler that looks at the player is stomped up to 1.2 tiles and shoved plain
// from 1.4 (nobody hit); one that lies across is stomped only to 0.58 tiles; a standing zombie in reach comes first.
#[test]
fn a_far_crawler_gets_a_plain_shove_and_a_standing_zombie_in_reach_wins() {
	let toward = std::f64::consts::PI;
	let across = std::f64::consts::FRAC_PI_2;
	// (distance, the way the crawler faces, the key is a stomp, the stomp touches it)
	let cells = [
		(1.2, toward, true, false),
		(1.4, toward, false, false),
		(0.6, across, false, false),
		(0.5, across, true, true),
	];
	for (distance, facing, stomps, touches) in cells {
		let Some(mut game) = game_bare_handed() else {
			return;
		};
		place_target_looking(&mut game, (distance, 0.0), TargetPosture::Crawling, (facing, false));
		let seen = shove(&mut game);
		assert!(seen.shoves && seen.stomps == stomps, "{distance} tiles: {seen:?}");
		assert_eq!(!seen.hits.is_empty(), touches, "{distance} tiles: {seen:?}");
	}
	let Some(mut game) = game_bare_handed() else {
		return;
	};
	place_target(&mut game, 0.5, 0.0, TargetPosture::Crawling);
	place_target(&mut game, 0.9, 10.0, TargetPosture::Standing);
	let both = shove(&mut game);
	assert!(both.shoves && !both.stomps, "{both:?}");
	assert_eq!(both.hits.len(), 1, "{both:?}");
	assert!(both.hits[0].ignore_damage, "the standing zombie is shoved");
}

// ledger: weapon.melee.state.001
// spec player-combat PA1: the shove key needs no aim and no weapon; a press during the delay of a swing is refused.
#[test]
fn the_shove_key_is_refused_during_the_melee_delay() {
	let Some(mut game) = game_bare_handed() else {
		return;
	};
	place_target(&mut game, 0.8, 0.0, TargetPosture::Standing);
	support::melee_game::press_shove(&mut game);
	// the node ends and sets the delay 40 updates after the press (the stock's 40.7); the delay is still running at 44
	for _ in 0..44 {
		game.tick();
	}
	assert!(melee_delay(&game) > 0.0, "the shove's delay is running");
	let before = support::melee_game::take_hits(&mut game).len();
	assert_eq!(before, 1);
	support::melee_game::press_shove(&mut game);
	for _ in 0..3 {
		game.tick();
	}
	assert!(support::melee_game::take_hits(&mut game).is_empty());
}

// ledger: sim.player.combat.attackvars.001, sim.player.combat.noise.001
// spec weapon-melee WM10, player-combat PA3 3, PA14, PA18, PA20: a knife swing inside its minimum range at a zombie from behind that has no target is a close
// kill: always critical, a noise of 4 only and a fifth of the endurance of the hit.
#[test]
fn a_knife_close_kill_from_behind_is_critical_quiet_and_cheap() {
	let Some(mut game) = game_holding("Base.KitchenKnife", false) else {
		return;
	};
	place_target_looking(&mut game, (0.4, 0.0), TargetPosture::Standing, (0.0, false));
	let seen = swing(&mut game);
	assert!(seen.started && !seen.shoves, "{seen:?}");
	assert!(seen.critical, "from behind, no target: always critical: {seen:?}");
	assert_eq!(seen.hits.len(), 1, "{seen:?}");
	assert_eq!(hit_radii(&seen), vec![4], "{seen:?}");
	assert_eq!(hit_sounds(&seen), vec![(5, 1)], "{seen:?}");
	assert!(seen.endurance_before_hit > seen.endurance_at_hit, "the swing and the hit are paid: {seen:?}");
}

// spec weapon-melee "Reach" (the knife swings at 0.5 to 1.1 tiles, never shoves) and player-combat PA3 3: with more than one zombie chasing the player the
// knife's click inside its minimum range is a shove.
#[test]
fn a_knife_swings_up_close_and_shoves_when_two_zombies_chase_the_player() {
	let Some(mut game) = game_holding("Base.KitchenKnife", false) else {
		return;
	};
	place_target(&mut game, 0.4, 0.0, TargetPosture::Standing);
	let alone = swing(&mut game);
	assert!(!alone.shoves, "one chaser: a close kill or a swing: {alone:?}");
	let Some(mut game) = game_holding("Base.KitchenKnife", false) else {
		return;
	};
	place_target(&mut game, 0.4, 0.0, TargetPosture::Standing);
	place_target(&mut game, 2.5, 90.0, TargetPosture::Standing);
	let crowded = swing(&mut game);
	assert!(crowded.shoves, "two chasers: a shove: {crowded:?}");
	assert!(crowded.hits.iter().all(|hit| hit.ignore_damage));
}

/// The Strength level of the stock's solo character.
const STRENGTH_LEVEL: u8 = 5;
/// The stock's 50 shoves at a fresh `Generic01` zombie: mean damage number and its standard error (weapon-melee WM8a, evidence 5).
const STOCK_SHOVE_MEAN: f64 = 0.558;
const STOCK_SHOVE_ERROR: f64 = 0.021;
/// The stock's 30 stomps at a fresh `Generic01` crawler: mean damage number (printed, not a gate: QUESTIONS `weapon.melee.stomp.002`).
const STOCK_STOMP_MEAN: f64 = 2.97;
const SHOVES: u64 = 300;
const STOMPS: u64 = 30;

/// The damage numbers of `count` hits of `press` at a fresh `Generic01` zombie each time, at Strength 5.
fn numbers_at_fresh_zombies(
	press: fn(&mut support::player_game::Game) -> Swing,
	posture: TargetPosture,
	distance: f64,
	count: u64,
) -> Option<Vec<f64>> {
	zombie_dressing()?;
	let mut game = game_bare_handed()?;
	game.runner
		.world
		.get::<&mut Skills>(game.player)
		.expect("skills")
		.set_level_debug(Perk::Strength, STRENGTH_LEVEL);
	let target = place_target(&mut game, distance, 0.0, posture);
	Some(
		(0..count)
			.map(|serial| {
				dress_target(&mut game, target, GENERIC_OUTFIT, serial);
				let seen = press(&mut game);
				let [hit] = seen.hits.as_slice() else {
					panic!("one hit an attack: {seen:?}");
				};
				f64::from(hit.damage_number)
			})
			.collect(),
	)
}

fn mean_and_error(values: &[f64]) -> (f64, f64) {
	let mean = values.iter().sum::<f64>() / values.len() as f64;
	let variance = values.iter().map(|value| (value - mean).powi(2)).sum::<f64>() / (values.len() as f64 - 1.0);
	(mean, (variance / values.len() as f64).sqrt())
}

// ledger: weapon.melee.roll.armour.001, weapon.melee.shove.endurance.001
// spec weapon-melee WM8a, evidence 5: the shove's number (bare hands, 0.2 to 0.4 doubled, times the armour of the part) at 300 fresh `Generic01` zombies averages
// about 0.51 and the stock's 50 shoves 0.558 +- 0.021: within 3 standard errors of the two.
#[test]
fn the_shoves_at_armoured_zombies_average_the_stocks_number() {
	let Some(numbers) = numbers_at_fresh_zombies(shove, TargetPosture::Standing, 0.8, SHOVES) else {
		return;
	};
	let (mean, error) = mean_and_error(&numbers);
	let z = (STOCK_SHOVE_MEAN - mean) / error.hypot(STOCK_SHOVE_ERROR);
	eprintln!("shove: ours {mean:.3} +- {error:.3} (n {SHOVES}), the stock's {STOCK_SHOVE_MEAN} +- {STOCK_SHOVE_ERROR}: {z:+.2} standard errors");
	assert!(z.abs() <= 3.0, "{z}");
	assert!(numbers.iter().all(|number| *number <= 0.8 + 1e-4), "no shove above the undefended top");
}

// spec weapon-melee WM7 (e), WM8a, QUESTIONS weapon.melee.stomp.002: the stomp's number at 30 fresh `Generic01` crawlers, printed against the stock's mean 2.97
// (the model's 3.27); it is not a gate, the stock's shape has more hits at 3.05 to 3.4 than the model.
#[test]
fn the_stomps_at_armoured_crawlers_are_printed_against_the_stocks() {
	let Some(numbers) = numbers_at_fresh_zombies(shove, TargetPosture::Crawling, 0.5, STOMPS) else {
		return;
	};
	let (mean, error) = mean_and_error(&numbers);
	eprintln!("stomp: ours {mean:.3} +- {error:.3} (n {STOMPS}), the stock's {STOCK_STOMP_MEAN}");
	assert!(numbers.iter().all(|number| *number > 0.0));
}

//! The reports a melee swing makes for the Lua events, through the scheduler on the install's animation data (task WPN-8b; weapon-melee WM1, WM16, WM18,
//! WM19): the size of the hit list at the collision moment, the part a hit names, the damage of the character-hit event, the shove and the spear's kind.

mod support;

use pz_actors::AttackReport;
use pz_actors::SimOptions;
use pz_actors::combat::hit_list::TargetPosture;
use pz_actors::combat::hit_on_zombie::ZombieHitPart;
use support::melee_game::{Swing, game_holding, place_target, set_health, struck_of, swing};

/// The collision moment's size of the hit list, as the report names it.
fn hit_count(seen: &Swing) -> Option<usize> {
	seen.reports.iter().find_map(|report| match report {
		AttackReport::HitPoint {
			hit_count,
			..
		} => Some(*hit_count),
		_ => None,
	})
}

fn parts_of(seen: &Swing) -> Vec<ZombieHitPart> {
	seen.reports
		.iter()
		.filter_map(|report| match report {
			AttackReport::ZombieHit {
				part,
				..
			} => Some(*part),
			_ => None,
		})
		.collect()
}

// ledger: weapon.melee.xp.001
#[test]
fn the_collision_moment_reports_the_size_of_the_hit_list_and_a_swing_at_nothing_reports_none() {
	let Some(mut game) = game_holding("Base.BaseballBat", true) else {
		return;
	};
	let nothing = swing(&mut game);
	assert_eq!(hit_count(&nothing), Some(0), "{nothing:?}");
	place_target(&mut game, 1.0, 0.0, TargetPosture::Standing);
	place_target(&mut game, 1.2, 10.0, TargetPosture::Standing);
	let one = swing(&mut game);
	assert_eq!(hit_count(&one), Some(1), "the bat hits one without the option: {one:?}");
	game.runner.resources.write::<SimOptions>().expect("the options").multi_hit_zombies = true;
	let two = swing(&mut game);
	assert_eq!(hit_count(&two), Some(2), "the bat's most is 2: {two:?}");
}

// ledger: weapon.melee.events.001
#[test]
fn a_hit_reports_all_its_events_in_order_at_the_hit_point() {
	let Some(mut game) = game_holding("Base.BaseballBat", true) else {
		return;
	};
	let zombie = place_target(&mut game, 1.0, 0.0, TargetPosture::Standing);
	let seen = swing(&mut game);
	let [hit] = seen.hits.as_slice() else {
		panic!("one hit: {seen:?}");
	};
	let order: Vec<&str> = seen
		.reports
		.iter()
		.map(|report| match report {
			AttackReport::Started {
				..
			} => "started",
			AttackReport::HitPoint {
				..
			} => "hit point",
			AttackReport::ZombieHit {
				..
			} => "zombie hit",
			AttackReport::CharacterHit {
				..
			} => "character hit",
			AttackReport::Struck {
				..
			} => "struck",
			AttackReport::ObjectStruck {
				..
			} => "object struck",
			AttackReport::TreesStruck {
				..
			} => "trees struck",
			AttackReport::Finished {
				..
			} => "finished",
		})
		.collect();
	assert_eq!(
		order,
		["started", "hit point", "zombie hit", "character hit", "struck", "finished"],
		"{seen:?}"
	);
	let character_hit = seen.reports.iter().find_map(|report| match report {
		AttackReport::CharacterHit {
			target,
			damage,
			bare_hands,
			..
		} => Some((*target, *damage, *bare_hands)),
		_ => None,
	});
	assert_eq!(character_hit, Some((zombie, hit.damage_number, false)));
	let struck = struck_of(&seen).expect("the swing has the Lua told what came of the hit");
	assert!(
		struck.experience && struck.trains_strength && !struck.bare_hands && !struck.killed,
		"the bat trains Strength: {struck:?}"
	);
	assert_eq!(struck.damage_number, hit.damage_number);
}

// ledger: weapon.melee.events.001
// spec weapon-melee WM18: the damage the character-hit event carries is the damage number of the roll, 300 bat swings.
#[test]
fn the_damage_of_the_character_hit_event_is_the_roll_of_the_hit_in_300_bat_swings() {
	let Some(mut game) = game_holding("Base.BaseballBat", true) else {
		return;
	};
	place_target(&mut game, 1.0, 0.0, TargetPosture::Standing);
	for number in 0..300 {
		let seen = swing(&mut game);
		let [hit] = seen.hits.as_slice() else {
			panic!("swing {number}: one hit: {seen:?}");
		};
		let told: Vec<f32> = seen
			.reports
			.iter()
			.filter_map(|report| match report {
				AttackReport::CharacterHit {
					damage,
					..
				} => Some(*damage),
				_ => None,
			})
			.collect();
		assert_eq!(told.len(), 1, "swing {number}: {seen:?}");
		assert!(
			(told[0] - hit.damage_number).abs() < 1e-4,
			"swing {number}: {told:?} against {hit:?}"
		);
	}
}

/// Pearson's chi-square of the counts of (upper torso, lower torso, head) against the expected shares.
fn chi_square(
	parts: &[ZombieHitPart],
	shares: [f64; 3],
) -> f64 {
	let count = |wanted: ZombieHitPart| parts.iter().filter(|part| **part == wanted).count() as f64;
	let seen = [
		count(ZombieHitPart::UpperTorso),
		count(ZombieHitPart::LowerTorso),
		count(ZombieHitPart::Head),
	];
	let total = parts.len() as f64;
	seen.iter()
		.zip(shares)
		.map(|(seen, share)| (seen - share * total).powi(2) / (share * total))
		.sum()
}

/// The parts of `swings` swings of `item` at a zombie 0.9 tiles ahead.
fn parts_of_swings(
	item: &str,
	both: bool,
	swings: usize,
) -> Option<Vec<ZombieHitPart>> {
	let mut game = game_holding(item, both)?;
	place_target(&mut game, 0.9, 0.0, TargetPosture::Standing);
	let mut parts = Vec::new();
	for _ in 0..swings {
		parts.extend(parts_of(&swing(&mut game)));
	}
	Some(parts)
}

/// 9.21 is the chi-square of two degrees of freedom at p 0.01 (the stock's own are 0.63 and 0.77).
const CHI_SQUARE_P_001: f64 = 9.21;

// ledger: weapon.melee.hitpart.001
#[test]
fn the_part_of_the_hit_event_follows_three_sevenths_three_sevenths_and_one_seventh_for_a_plain_swing()
 {
	// a knife never criticals, so all 600 swings are plain
	let Some(parts) = parts_of_swings("Base.KitchenKnife", false, 600) else {
		return;
	};
	assert_eq!(parts.len(), 600);
	let chi = chi_square(&parts, [3.0 / 7.0, 3.0 / 7.0, 1.0 / 7.0]);
	eprintln!("plain swings: chi-square {chi:.2} over {} events", parts.len());
	assert!(chi < CHI_SQUARE_P_001, "chi-square {chi}");
}

// ledger: weapon.melee.hitpart.001
#[test]
fn the_part_of_the_hit_event_follows_two_sevenths_two_sevenths_and_three_sevenths_for_a_critical_swing()
 {
	// the sledgehammer's swings are all critical
	let Some(mut game) = game_holding("Base.Sledgehammer", true) else {
		return;
	};
	place_target(&mut game, 1.3, 0.0, TargetPosture::Standing);
	let mut parts = Vec::new();
	for _ in 0..300 {
		let seen = swing(&mut game);
		assert!(seen.critical, "{seen:?}");
		parts.extend(parts_of(&seen));
	}
	assert_eq!(parts.len(), 300);
	let chi = chi_square(&parts, [2.0 / 7.0, 2.0 / 7.0, 3.0 / 7.0]);
	eprintln!("critical swings: chi-square {chi:.2} over {} events", parts.len());
	assert!(chi < CHI_SQUARE_P_001, "chi-square {chi}");
}

// ledger: weapon.melee.xp.002, weapon.melee.events.001
// spec weapon-melee WM18, WM19: a shove at a standing zombie is a hit with the bare-hands weapon (its damage ignored) that fires no experience event and trains
// Strength; the outcome reports of the hit (the survivor, the kill) are the zombies' stage's.
#[test]
fn a_shove_reports_its_hit_with_bare_hands_and_asks_for_a_hit_whose_damage_is_ignored() {
	let Some(mut game) = game_holding("Base.BaseballBat", true) else {
		return;
	};
	let zombie = place_target(&mut game, 0.4, 0.0, TargetPosture::Standing);
	let seen = swing(&mut game);
	assert!(seen.shoves, "{seen:?}");
	assert_eq!(hit_count(&seen), Some(1), "{seen:?}");
	assert_eq!(seen.hits.len(), 1, "{seen:?}");
	let hit = &seen.hits[0];
	assert!(hit.zombie == zombie && hit.ignore_damage, "{hit:?}");
	let struck = struck_of(&seen).expect("the shove has the Lua told what came of the hit");
	assert!(struck.trains_strength && !struck.experience && struck.bare_hands, "{struck:?}");
	assert_eq!(struck.maintenance, None, "a shove earns no Maintenance experience");
	assert!(
		seen.reports.iter().all(|report| match report {
			AttackReport::Started {
				bare_hands,
				..
			}
			| AttackReport::HitPoint {
				bare_hands,
				..
			}
			| AttackReport::ZombieHit {
				bare_hands,
				..
			}
			| AttackReport::CharacterHit {
				bare_hands,
				..
			}
			| AttackReport::Finished {
				bare_hands,
				..
			} => *bare_hands,
			| AttackReport::Struck {
				bare_hands,
				..
			} => *bare_hands,
			// a shove tries no objects
			AttackReport::ObjectStruck {
				..
			}
			| AttackReport::TreesStruck {
				..
			} => false,
		}),
		"every event of a shove carries the bare-hands weapon: {seen:?}"
	);
}

// ledger: weapon.melee.kind.001
// spec weapon-melee WM1: a spear thrust at a target beyond 1.25 tiles with no other zombie within 1.7 tiles of it is overhead, 39 of 39.
#[test]
fn a_spear_at_a_lone_far_target_strikes_overhead_every_time() {
	let Some(mut game) = game_holding("Base.SpearCrafted", true) else {
		return;
	};
	place_target(&mut game, 1.3, 0.0, TargetPosture::Standing);
	for number in 0..39 {
		let seen = swing(&mut game);
		assert_eq!(seen.attack_type, "overhead", "swing {number}: {seen:?}");
	}
}

// ledger: weapon.melee.kind.001
// spec weapon-melee WM1: with another zombie within 1.7 tiles of the target the spear keeps the drawn kind, which is always the default.
#[test]
fn a_spear_with_another_zombie_near_its_target_keeps_the_default_kind() {
	let Some(mut game) = game_holding("Base.SpearCrafted", true) else {
		return;
	};
	place_target(&mut game, 1.3, 0.0, TargetPosture::Standing);
	// one tile from the target and far outside the cone, so only the kind rule sees it
	let (east, south) = game.place();
	game.runner.world.spawn((
		pz_actors::placement::Position {
			x: east + 1.3,
			y: south + 1.0,
			level: 0,
		},
		pz_actors::placement::Facing(0.0),
		pz_actors::MeleeTarget::standing(),
	));
	for number in 0..39 {
		let seen = swing(&mut game);
		assert_eq!(seen.attack_type, "default", "swing {number}: {seen:?}");
	}
}

// ledger: weapon.melee.events.001
// spec weapon-melee WM18 (measured, golden `wpn3_xp`): one target's whole sequence before the next target's, all in the update of the hit point.
#[test]
fn the_events_of_two_targets_come_one_target_after_the_other_in_the_update_of_the_hit_point() {
	let Some(mut game) = game_holding("Base.BaseballBat", true) else {
		return;
	};
	let first = place_target(&mut game, 1.0, 0.0, TargetPosture::Standing);
	let second = place_target(&mut game, 1.2, 10.0, TargetPosture::Standing);
	game.runner.resources.write::<SimOptions>().expect("the options").multi_hit_zombies = true;
	let seen = swing(&mut game);
	let sequence: Vec<(&str, Option<pz_entities::hecs::Entity>)> = seen
		.reports
		.iter()
		.filter_map(|report| match report {
			AttackReport::ZombieHit { zombie, .. } => Some(("zombie hit", Some(*zombie))),
			AttackReport::CharacterHit { target, .. } => Some(("character hit", Some(*target))),
			AttackReport::Struck { target, .. } => Some(("struck", Some(*target))),
			_ => None,
		})
		.collect();
	let expected: Vec<_> = [first, second]
		.into_iter()
		.flat_map(|target| ["zombie hit", "character hit", "struck"].map(|name| (name, Some(target))))
		.collect();
	assert_eq!(sequence, expected, "{seen:?}");
}

// ledger: weapon.melee.events.001
// spec weapon-melee WM18, WM19: a hit that takes the rest of the target's health is reported as a kill when it is made, so `OnZombieDead` and the hit events
// fire in the update of the hit point; a hit that leaves the target alive is reported as one that trains Strength.
#[test]
fn a_hit_that_takes_the_rest_of_the_health_is_reported_as_a_kill_at_the_hit_point() {
	let Some(mut game) = game_holding("Base.BaseballBat", true) else {
		return;
	};
	let zombie = place_target(&mut game, 1.0, 0.0, TargetPosture::Standing);
	set_health(&mut game, zombie, 0.01);
	let seen = swing(&mut game);
	let struck = struck_of(&seen).expect("the hit is told");
	assert!(struck.killed && struck.experience, "{struck:?}");
	set_health(&mut game, zombie, 1000.0);
	let seen = swing(&mut game);
	let struck = struck_of(&seen).expect("the hit is told");
	assert!(!struck.killed && struck.trains_strength, "{struck:?}");
}

/// The Maintenance experience of 300 swings of `item` at a zombie 1.0 tile ahead: how many swings earned it and each amount.
fn maintenance_of_swings(
	item: &str,
	both: bool,
	swings: usize,
) -> Option<Vec<Option<f32>>> {
	let mut game = game_holding(item, both)?;
	place_target(&mut game, 1.0, 0.0, TargetPosture::Standing);
	Some((0..swings).map(|_| struck_of(&swing(&mut game)).expect("a hit").maintenance).collect())
}

// ledger: weapon.wear.xp.001
// spec weapon-wear WW8, measured on the stock (golden `wpn3_xp`): half of the hits earn Maintenance experience, `2 x min(1, 10 / ConditionLowerChanceOneIn)`
// before the boost, none for a weapon with the tag `nomaintenancexp` (the plank).
#[test]
fn half_of_the_hits_earn_maintenance_experience_and_a_plank_earns_none() {
	let Some(bat) = maintenance_of_swings("Base.BaseballBat", true, 300) else {
		return;
	};
	let earned: Vec<f32> = bat.iter().flatten().copied().collect();
	// 300 draws of one in two: 150 with a standard deviation of 8.7; the stock's own count is 8 of 20
	assert!((150 - 26..=150 + 26).contains(&earned.len()), "{} of 300", earned.len());
	assert!(earned.iter().all(|amount| (amount - 1.0).abs() < 1e-6), "the bat's 2 x 10 / 20: {earned:?}");
	let plank = maintenance_of_swings("Base.Plank", true, 100).expect("the plank");
	assert!(plank.iter().all(Option::is_none), "{plank:?}");
}

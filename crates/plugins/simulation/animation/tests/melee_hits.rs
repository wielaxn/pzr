//! Who a melee swing hits, and what it does to them, through the scheduler on the install's animation data (task WPN-8; player-combat PA2, PA3, PA12, PA13;
//! weapon-melee WM6 to WM9, "Measured on the stock"). The stock numbers are the golden `wpn2_melee-20261118T072027Z-6dfbca` (`.local/golden/wpn_probes2/`):
//! the reach and shove edge of each weapon (`ringw`), the attack kinds (`kind`), the floor swing at a crawler.

mod support;

use pz_actors::SimOptions;
use pz_actors::combat::hit_list::TargetPosture;
use pz_actors::combat::hit_on_zombie::{ZombieHit, hit_zombie, hitting_mod};
use support::melee_game::{game_holding, place_target, swing};

/// What a click at a zombie straight ahead does: a shove, a swing that hits, a swing that hits nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Click {
	Shove,
	Hit,
	Miss,
}

use Click::{Hit, Miss, Shove};

/// The distances the stock's probe tried, in tiles.
const DISTANCES: [f64; 14] = [
	0.5, 0.7, 0.8, 0.9, 1.0, 1.1, 1.2, 1.3, 1.4, 1.5, 1.6, 1.8, 2.0, 2.2,
];

/// The click of one weapon at each distance of [`DISTANCES`], from the stock's table (`wpn2_report.py RUN --part ringw`).
struct Ring {
	label: &'static str,
	item: &'static str,
	both: bool,
	clicks: [Click; 14],
}

const RINGS: [Ring; 6] = [
	Ring {
		label: "knife",
		item: "Base.KitchenKnife",
		both: false,
		clicks: [
			Hit, Hit, Hit, Hit, Hit, Hit, Miss, Miss, Miss, Miss, Miss, Miss, Miss, Miss,
		],
	},
	Ring {
		label: "hammer",
		item: "Base.Hammer",
		both: false,
		clicks: [
			Shove, Shove, Shove, Hit, Hit, Hit, Hit, Hit, Miss, Miss, Miss, Miss, Miss, Miss,
		],
	},
	Ring {
		label: "axe_both",
		item: "Base.Axe",
		both: true,
		clicks: [
			Shove, Shove, Shove, Hit, Hit, Hit, Hit, Hit, Hit, Miss, Miss, Miss, Miss, Miss,
		],
	},
	Ring {
		label: "machete",
		item: "Base.Machete",
		both: false,
		clicks: [
			Shove, Shove, Shove, Hit, Hit, Hit, Hit, Hit, Hit, Miss, Miss, Miss, Miss, Miss,
		],
	},
	Ring {
		label: "sledge_both",
		item: "Base.Sledgehammer",
		both: true,
		clicks: [
			Shove, Shove, Shove, Shove, Hit, Hit, Hit, Hit, Hit, Hit, Miss, Miss, Miss, Miss,
		],
	},
	Ring {
		label: "spear_both",
		item: "Base.SpearCrafted",
		both: true,
		clicks: [
			Shove, Shove, Shove, Shove, Shove, Shove, Shove, Hit, Hit, Hit, Hit, Miss, Miss, Miss,
		],
	},
];

fn click_at(ring: &Ring, distance: f64) -> Option<Click> {
	let mut game = game_holding(ring.item, ring.both)?;
	place_target(&mut game, distance, 0.0, TargetPosture::Standing);
	let seen = swing(&mut game);
	assert!(
		seen.started,
		"{} at {distance}: the press started a swing",
		ring.label
	);
	Some(if seen.shoves {
		Shove
	} else if seen.hits.is_empty() {
		Miss
	} else {
		Hit
	})
}

// ledger: weapon.melee.reach.001, sim.player.combat.range.001
#[test]
fn each_weapons_reach_and_shove_edge_are_the_stocks() {
	let mut wrong = Vec::new();
	for ring in &RINGS {
		for (distance, expected) in DISTANCES.iter().zip(ring.clicks) {
			let Some(got) = click_at(ring, *distance) else {
				return;
			};
			if got != expected {
				wrong.push(format!(
					"{} at {distance}: stock {expected:?}, ours {got:?}",
					ring.label
				));
			}
		}
	}
	assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// ledger: sim.player.combat.cone.001
#[test]
fn the_bats_cone_holds_to_forty_degrees_each_side() {
	let mut wrong = Vec::new();
	for (degrees, expected) in [
		(0.0, true),
		(20.0, true),
		(-20.0, true),
		(40.0, true),
		(60.0, false),
		(-60.0, false),
	] {
		let Some(mut game) = game_holding("Base.BaseballBat", true) else {
			return;
		};
		place_target(&mut game, 1.0, degrees, TargetPosture::Standing);
		let seen = swing(&mut game);
		if seen.hits.is_empty() == expected {
			wrong.push(format!(
				"{degrees} degrees: hit {} against the stock's {expected}",
				!seen.hits.is_empty()
			));
		}
	}
	assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// ledger: sim.player.combat.order.001, zombie.hit.multihit.001
#[test]
fn one_zombie_is_hit_by_a_swing_out_of_three_within_reach() {
	let Some(mut game) = game_holding("Base.BaseballBat", true) else {
		return;
	};
	for (distance, degrees) in [(1.0, 0.0), (1.2, 10.0), (1.1, -10.0)] {
		place_target(&mut game, distance, degrees, TargetPosture::Standing);
	}
	for _ in 0..4 {
		let seen = swing(&mut game);
		assert_eq!(seen.hits.len(), 1, "one target per swing: {seen:?}");
	}
}

// ledger: weapon.melee.nodes.001, sim.player.combat.attackvars.001
#[test]
fn a_crawler_is_struck_with_the_floor_node_and_a_standing_zombie_with_the_ordinary_one() {
	let Some(mut game) = game_holding("Base.BaseballBat", true) else {
		return;
	};
	place_target(&mut game, 0.7, 0.0, TargetPosture::Crawling);
	let floor = swing(&mut game);
	assert!(floor.on_floor, "the floor flag of the press: {floor:?}");
	assert!(
		floor.nodes.contains("OnFloor"),
		"the floor node plays: {}",
		floor.nodes
	);
	assert_eq!(floor.hits.len(), 1, "{floor:?}");
	let Some(mut game) = game_holding("Base.BaseballBat", true) else {
		return;
	};
	place_target(&mut game, 1.0, 0.0, TargetPosture::Standing);
	let standing = swing(&mut game);
	assert!(
		!standing.on_floor && !standing.nodes.contains("OnFloor"),
		"{standing:?}"
	);
}

/// The stock's counts of the attack kinds of one weapon: the item, both hands, the distance of the zombie, the swings, the kinds with their counts.
type KindRow<'a> = (&'a str, bool, f64, usize, &'a [(&'a str, usize)]);

/// One swing's kind from a swing at a standing zombie 0.9 tiles ahead (1.3 for the sledgehammer and the spear), as the stock's `kind` block does.
fn kinds(
	item: &str,
	both: bool,
	distance: f64,
	swings: usize,
) -> Option<std::collections::BTreeMap<String, usize>> {
	let mut game = game_holding(item, both)?;
	place_target(&mut game, distance, 0.0, TargetPosture::Standing);
	let mut shares = std::collections::BTreeMap::new();
	for _ in 0..swings {
		let seen = swing(&mut game);
		*shares.entry(seen.attack_type).or_insert(0) += 1;
	}
	Some(shares)
}

/// The 95 percent interval of a share seen `seen` times in `swings` swings (the normal approximation widened by a continuity half-swing).
fn interval(seen: usize, swings: usize) -> (f64, f64) {
	let n = swings as f64;
	let p = seen as f64 / n;
	let half = 1.96 * (p * (1.0 - p) / n).sqrt() + 0.5 / n;
	(p - half, p + half)
}

// ledger: weapon.melee.kind.001
#[test]
fn the_attack_kind_shares_are_inside_the_stocks_interval_of_its_counts() {
	// the stock's counts (the spear: the 40 swings it made before it broke, all overhead; the knife: the held-out 300 swings of golden `wpn3_xp`, the earlier 57 were
	// chance); ours make as many swings as the stock, at least 100
	let rows: [KindRow; 5] = [
		(
			"Base.BaseballBat",
			true,
			0.9,
			100,
			&[("default", 47), ("uppercut", 28), ("overhead", 25)],
		),
		(
			"Base.Hammer",
			false,
			0.9,
			100,
			&[("default", 48), ("uppercut", 30), ("overhead", 22)],
		),
		(
			"Base.Sledgehammer",
			true,
			1.3,
			50,
			&[("default", 32), ("overhead", 18)],
		),
		("Base.SpearCrafted", true, 1.3, 40, &[("overhead", 40)]),
		(
			"Base.KitchenKnife",
			false,
			0.9,
			300,
			&[("default", 150), ("overhead", 82), ("uppercut", 68)],
		),
	];
	let mut wrong = Vec::new();
	for (item, both, distance, stock_swings, stock) in rows {
		let our_swings = stock_swings.max(100);
		let Some(ours) = kinds(item, both, distance, our_swings) else {
			return;
		};
		for (kind, count) in stock {
			let (low, high) = interval(*count, stock_swings);
			let share = *ours.get(*kind).unwrap_or(&0) as f64 / our_swings as f64;
			if share < low || share > high {
				wrong.push(format!(
					"{item} {kind}: ours {share:.2}, the stock's interval {low:.2} to {high:.2}"
				));
			}
		}
	}
	assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The damage a hit applies with the report's numbers, the zombie facing the attacker with no recent hits.
fn applied(report: &pz_actors::HitReport) -> f32 {
	hit_zombie(&ZombieHit {
		weapon: report.weapon,
		weapon_level: report.weapon_level,
		strength_level: report.strength_level,
		damage_number: report.damage_number,
		delta: report.delta,
		damage_multiplier: report.damage_multiplier,
		held_in_both_hands: report.held_in_both_hands,
		zombie_faces_attacker: true,
		recent_hits: 0,
		remote: false,
		ignore_damage: false,
	})
	.damage_applied
}

#[test]
fn a_swing_that_hits_asks_for_the_hit_with_the_rolled_number_and_the_distance_factor() {
	let Some(mut game) = game_holding("Base.BaseballBat", true) else {
		return;
	};
	let zombie = place_target(&mut game, 1.0, 0.0, TargetPosture::Standing);
	let seen = swing(&mut game);
	let [hit] = seen.hits.as_slice() else {
		panic!("one hit: {seen:?}");
	};
	assert_eq!(seen.hit_points, 1, "one collision moment a swing: {seen:?}");
	assert_eq!(hit.zombie, zombie);
	assert_eq!(hit.attacker, game.player);
	// the first target takes double the bat's range 0.8 to 1.1, times the hitting modifier of the player's Strength (perk 0: no bonus); the factor is 2 x 1.0 / 1.25
	let hitting = hitting_mod(hit.strength_level);
	assert!(
		(1.6 * hitting..=2.2 * hitting).contains(&hit.damage_number),
		"{hit:?}"
	);
	assert!((hit.delta - 1.6).abs() < 1e-5, "{hit:?}");
	assert_eq!(
		hit.knocks_down, seen.critical,
		"a critical hit knocks the zombie down"
	);
	assert!(applied(hit) > 0.0);
}

// ledger: weapon.melee.costs.001, sim.player.combat.noise.001
#[test]
fn a_swing_at_nothing_pays_its_endurance_and_makes_no_noise_a_hit_adds_its_cost_and_a_noise_of_eight()
 {
	let Some(mut game) = game_holding("Base.BaseballBat", true) else {
		return;
	};
	let nothing = swing(&mut game);
	// (2 x 0.18 x 0.3) x 0.04 for the bat's weight of 2
	let paid =
		|seen: &support::melee_game::Swing| seen.endurance_before_hit - seen.endurance_at_hit;
	assert!((paid(&nothing) - 0.004_32).abs() < 1e-4, "{nothing:?}");
	assert!(
		nothing.noises.is_empty(),
		"a swing at nothing makes no noise: {nothing:?}"
	);
	place_target(&mut game, 1.0, 0.0, TargetPosture::Standing);
	let hit = swing(&mut game);
	let spent = paid(&hit);
	// the swing's cost and the hit's, 2 x 0.28 x 0.3 x 0.04 at most (the share of the greatest damage the hit did)
	assert!(
		(0.004_32 + 0.000_1..=0.004_32 + 0.006_72 + 1e-4).contains(&spent),
		"{spent}: {hit:?}"
	);
	assert_eq!(
		hit.noises.first().map(|noise| noise.radius),
		Some(8),
		"{hit:?}"
	);
	assert!(
		hit.noises
			.iter()
			.all(|noise| matches!((noise.radius, noise.volume), (8, 8) | (10, 10) | (16, 16) | (5, 1))),
		"{hit:?}"
	);
	assert_eq!(
		hit.noises.last().map(|noise| (noise.radius, noise.volume)),
		Some((5, 1)),
		"the sound the weapon's hit makes comes with the hit: {hit:?}"
	);
}

// ledger: zombie.hit.multihit.001, weapon.melee.roll.terms.001
#[test]
fn with_the_multi_hit_option_the_bat_hits_two_and_the_second_takes_half_the_first() {
	let Some(mut game) = game_holding("Base.BaseballBat", true) else {
		return;
	};
	game.runner
		.resources
		.write::<SimOptions>()
		.expect("the options")
		.multi_hit_zombies = true;
	place_target(&mut game, 1.0, 0.0, TargetPosture::Standing);
	place_target(&mut game, 1.2, 10.0, TargetPosture::Standing);
	let seen = swing(&mut game);
	let [first, second] = seen.hits.as_slice() else {
		panic!("the bat's hit count of 2: {seen:?}");
	};
	// the hit index divides by (i + 1) x 0.5: the first number is twice the draw, the second is the draw
	let hitting = hitting_mod(first.strength_level);
	assert!(
		(1.6 * hitting..=2.2 * hitting).contains(&first.damage_number),
		"{first:?}"
	);
	assert!(
		(0.8 * hitting..=1.1 * hitting).contains(&second.damage_number),
		"{second:?}"
	);
}

//! What one blow of a weapon takes from the objects a swing reaches: a door, a barricade, a built object, a tree, and what the swing costs the wielder for a door
//! (spec `sim/weapon-melee.md` WM12a to WM14; `sim/doors-windows.md` D7; `sim/weapon-wear.md` WW2).
//!
//! Plain functions over numbers and the draw of the door's rare damage. The weapon's door and tree damage are the script's values; the sharpness share is the one of `swing_roll::sharpness_share`.

use pz_core::rng::WorldRng;

/// WM12a: the factor of the wielder's Strength level (0 to 10) on a door's first damage and on its rare extra damage. The table is as it stands: level 4 above level 5.
const STRENGTH_FACTORS: [f32; 11] = [0.5, 0.63, 0.76, 0.89, 1.02, 1.0, 1.15, 1.27, 1.3, 1.45, 1.7];
/// WM12a: a door loses `floor(2 x dd x S)`.
const DOOR_FIRST_TIMES: f32 = 2.0;
/// WM12a: and one time in ten `floor(6 x dd x S)` more.
const DOOR_EXTRA_TIMES: f32 = 6.0;
/// WM12a: the one in this many blows that take the extra damage.
const DOOR_EXTRA_ONE_IN: u64 = 10;
/// WM12a: whether a blow on a door takes the extra damage: one blow in ten.
pub fn door_blow_takes_the_extra(rng: &mut WorldRng) -> bool {
	rng.below(DOOR_EXTRA_ONE_IN) == 0
}

/// WM12c, doors-windows D7: a barricade loses five times the weapon's door damage from its last plank.
const BARRICADE_TIMES: i32 = 5;
/// WM12a: the endurance a door blow costs by the wielder's Fitness level 0 to 9 (level 10 costs none), before the factors below.
const DOOR_EXERTION_BY_FITNESS: [f32; 10] =
	[0.01, 0.007, 0.0065, 0.006, 0.005, 0.004, 0.0035, 0.003, 0.0025, 0.002];
/// WM12a: the factor every door blow's endurance cost has, times the update multiplier.
const DOOR_EXERTION_FACTOR: f32 = 0.625;
/// WM12a: the Jogger trait lowers the door blow's endurance cost to this share.
const JOGGER_EXERTION_SHARE: f32 = 0.9;
/// WM13: an Axeman's blow with an axe is this much stronger on a tree (the product is not truncated).
const AXEMAN_TREE_FACTOR: f32 = 1.5;
/// A weapon whose script value is below this does nothing to a door or a tree.
const SMALLEST_EFFECTIVE_SCRIPT_VALUE: f32 = 1.0;

/// WM12a: the factor of the wielder's Strength level on a door; a level above 10 counts as 10.
pub fn strength_factor(level: u8) -> f32 {
	STRENGTH_FACTORS[usize::from(level).min(STRENGTH_FACTORS.len() - 1)]
}

/// WW2, WM12a, WM13: a script's door or tree damage after the edge's sharpness share, truncated, at least 1 when the script's value is 1 or more and 0 when it is
/// below 1.
pub fn sharpened_script_damage(
	script_value: f32,
	sharpness_share: f32,
) -> i32 {
	if script_value < SMALLEST_EFFECTIVE_SCRIPT_VALUE {
		return 0;
	}
	((script_value * sharpness_share) as i32).max(1)
}

/// WM12a: how much health a door loses to one blow of `door_damage` (`dd`) at the wielder's Strength level: `floor(2 dd S)`, and with the draw of the rare case
/// (one in [`DOOR_EXTRA_ONE_IN`]) `floor(6 dd S)` more.
pub fn door_health_fall(
	door_damage: i32,
	strength_level: u8,
	extra: bool,
) -> i32 {
	let factor = strength_factor(strength_level);
	let first = (DOOR_FIRST_TIMES * door_damage as f32 * factor) as i32;
	if extra {
		first + (DOOR_EXTRA_TIMES * door_damage as f32 * factor) as i32
	} else {
		first
	}
}

/// WM12c: how much a barricade loses to one blow of `door_damage` (the last plank, or the sheet).
pub fn barricade_health_fall(door_damage: i32) -> i32 {
	BARRICADE_TIMES * door_damage
}

/// WM12a: the endurance a blow on a door costs the wielder beyond the swing's own cost: by Fitness level (none at 10), times 0.625 and the update multiplier, times 0.9
/// for a Jogger.
pub fn door_exertion(
	fitness_level: u8,
	update_multiplier: f32,
	jogger: bool,
) -> f32 {
	let Some(by_level) = DOOR_EXERTION_BY_FITNESS.get(usize::from(fitness_level)) else {
		return 0.0;
	};
	let share = if jogger {
		JOGGER_EXERTION_SHARE
	} else {
		1.0
	};
	by_level * DOOR_EXERTION_FACTOR * update_multiplier * share
}

/// WM13: how much health a blow takes from a tree: the script's tree damage after the sharpness share, times 1.5 for an Axeman whose weapon lists the Axe category.
pub fn tree_health_fall(
	tree_damage: f32,
	sharpness_share: f32,
	axeman_with_axe: bool,
) -> f32 {
	let blow = sharpened_script_damage(tree_damage, sharpness_share) as f32;
	if axeman_with_axe {
		blow * AXEMAN_TREE_FACTOR
	} else {
		blow
	}
}

/// WM13: a tree's health after a blow: `floor(health - fall)`.
pub fn tree_health_after(
	health: i32,
	fall: f32,
) -> i32 {
	(health as f32 - fall).floor() as i32
}

#[cfg(test)]
mod tests {
	use super::*;

	// weapon.melee.objects.door.001, WM12a: the extra damage comes with chance 0.10 +- 0.015 over 10,000 blows.
	#[test]
	fn the_extra_door_damage_is_one_blow_in_ten() {
		let mut rng = WorldRng::from_seed(7);
		let extra = (0..10_000).filter(|_| door_blow_takes_the_extra(&mut rng)).count();
		let share = extra as f64 / 10_000.0;
		assert!((share - 0.10).abs() <= 0.015, "{share}");
	}

	// weapon.melee.objects.door.001, WM12a: the axe's (35) two cases at Strength 0, 5 and 10: 35 or 140, 70 or 280, 119 or 476.
	#[test]
	fn the_axe_takes_35_or_140_at_strength_0_70_or_280_at_5_and_119_or_476_at_10() {
		for (level, plain, extra) in [(0u8, 35, 140), (5, 70, 280), (10, 119, 476)] {
			assert_eq!(door_health_fall(35, level, false), plain, "Strength {level}");
			assert_eq!(door_health_fall(35, level, true), extra, "Strength {level}");
		}
	}

	// WM12a: the bat's (5) pairs 5 or 20, 10 or 40, 17 or 68 and the knife's (1) 1 or 4, 2 or 8, 3 or 13 at Strength 0, 5, 10.
	#[test]
	fn the_bat_and_the_knife_take_the_numbers_of_the_spec() {
		for (damage, expected) in
			[(5, [(5, 20), (10, 40), (17, 68)]), (1, [(1, 4), (2, 8), (3, 13)])]
		{
			for (level, (plain, extra)) in [0u8, 5, 10].into_iter().zip(expected) {
				assert_eq!(
					door_health_fall(damage, level, false),
					plain,
					"dd {damage} Strength {level}"
				);
				assert_eq!(
					door_health_fall(damage, level, true),
					extra,
					"dd {damage} Strength {level}"
				);
			}
		}
	}

	// WM12a: every Strength level 0 to 10 and each weapon of the spec gives one of the two cases floor(2 dd S) and that plus floor(6 dd S).
	#[test]
	fn every_level_gives_the_first_damage_or_the_first_plus_the_extra() {
		for level in 0..=10u8 {
			for damage in [35, 40, 9, 8, 5, 1] {
				let first = (2.0 * damage as f32 * strength_factor(level)) as i32;
				let extra = (6.0 * damage as f32 * strength_factor(level)) as i32;
				assert_eq!(door_health_fall(damage, level, false), first);
				assert_eq!(door_health_fall(damage, level, true), first + extra);
			}
		}
	}

	// WW2: the share of a dull edge truncates and never takes a weapon of 1 or more below 1; a script value below 1 does nothing.
	#[test]
	fn sharpness_truncates_the_script_damage_and_keeps_one() {
		assert_eq!(sharpened_script_damage(35.0, 1.0), 35);
		assert_eq!(sharpened_script_damage(35.0, 0.5), 17);
		assert_eq!(sharpened_script_damage(1.0, 0.5), 1);
		assert_eq!(sharpened_script_damage(0.0, 1.0), 0);
		assert_eq!(sharpened_script_damage(0.5, 1.0), 0);
	}

	// WM12c: a barricade loses five times the door damage: the axe 175, the sledgehammer 200.
	#[test]
	fn a_barricade_takes_five_times_the_door_damage() {
		assert_eq!(barricade_health_fall(35), 175);
		assert_eq!(barricade_health_fall(40), 200);
	}

	// WM12a: the endurance of a door blow is the Fitness table times 0.625, nothing at level 10, and a Jogger's is 0.9 of it.
	#[test]
	fn the_exertion_follows_the_fitness_table() {
		assert!((door_exertion(5, 1.0, false) - 0.0025).abs() < 1e-9);
		assert!((door_exertion(0, 1.0, false) - 0.00625).abs() < 1e-9);
		assert_eq!(door_exertion(10, 1.0, false), 0.0);
		assert!((door_exertion(5, 1.0, true) - 0.00225).abs() < 1e-9);
		assert!((door_exertion(5, 2.0, false) - 0.005).abs() < 1e-9);
	}

	/// The blows of a weapon until a tree of `health` is at 0 or less.
	fn blows_to_fell(
		health: i32,
		fall: f32,
	) -> u32 {
		let mut left = health;
		let mut blows = 0;
		while left > 0 {
			left = tree_health_after(left, fall);
			blows += 1;
			assert!(blows < 10_000, "the weapon does nothing to the tree");
		}
		blows
	}

	/// The health of a tree of the sizes 1 to 8 (WM13).
	const TREE_HEALTH: [i32; 8] = [40, 40, 80, 160, 240, 320, 400, 560];

	// weapon.melee.trees.001, WM13: the hits to fell a tree of each size: the axe (35) 2, 2, 3, 5, 7, 10, 12, 16; an Axeman's axe (52.5) 1, 1, 2, 4, 5, 7, 8, 11; the axe at
	// sharpness 0 (17) 3, 3, 5, 10, 15, 19, 24, 33; a bat (1) the tree's health.
	#[test]
	fn the_hits_to_fell_a_tree_are_the_specs() {
		let axe = tree_health_fall(35.0, 1.0, false);
		let axeman = tree_health_fall(35.0, 1.0, true);
		let dull = tree_health_fall(35.0, 0.5, false);
		let bat = tree_health_fall(1.0, 1.0, false);
		let counts = |fall: f32| TREE_HEALTH.map(|health| blows_to_fell(health, fall));
		assert_eq!(counts(axe), [2, 2, 3, 5, 7, 10, 12, 16]);
		assert_eq!(counts(axeman), [1, 1, 2, 4, 5, 7, 8, 11]);
		assert_eq!(counts(dull), [3, 3, 5, 10, 15, 19, 24, 33]);
		assert_eq!(counts(bat), [40, 40, 80, 160, 240, 320, 400, 560]);
		assert_eq!(tree_health_fall(0.0, 1.0, false), 0.0, "the hammer does nothing to a tree");
	}
}

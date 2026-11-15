//! The condition of a weapon or a tool a fill spawns (spec: sim/loot-spawning.md LT11, LT13, LT14, LT19).

use pz_core::WorldRng;

use super::draws::{parts_begun, smallest_of_uniform, whole_between};
use super::wear::Wear;

// pzr:dev D520 the worn-tool shares follow fitted chances and a fitted spread of three draws, not the original's mechanism, and a tool's head condition is not set
/// LT11 (measured over 136 item types, 13,600 fills: 4,874 below the maximum against 4,811 expected): the chance that an item of a plain list that shows
/// its condition is given a condition below its maximum.
const PLAIN_WORN_CHANCE: f64 = 0.4;
/// LT14 (fitted: 21,400 fills of the items with a maximum of 10, all 14 maximums from 2 to 100 compared): the chance that a tool of a worn list is left at
/// condition 1; the rest follow the smallest of three draws.
const WORN_ONE_LEFT_CHANCE: f64 = 0.25;
/// LT14 (fitted with the chance above): the draws of which the smallest is the share of the maximum a worn tool is left with.
const WORN_SHARE_DRAWS: u32 = 3;
/// LT13: a tool of a trash list is left at this condition.
const TRASH_CONDITION: i32 = 1;

/// What a weapon or tool is, as far as the state rules ask.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToolProfile {
	pub condition_max: i32,
	/// A hand weapon of the script type for weapons: damaged by trash and worn lists.
	pub hand_weapon: bool,
	/// LT11: the item shows its condition, which is what a plain list wears.
	pub shows_condition: bool,
}

impl ToolProfile {
	/// Whether a trash or a worn list damages the item.
	fn is_damaged_by_wear(self) -> bool {
		self.hand_weapon || self.shows_condition
	}
}

/// The condition the item is given, or `None` when it keeps its maximum.
pub fn condition_at_spawn(
	tool: ToolProfile,
	wear: Wear,
	rng: &mut WorldRng,
) -> Option<i32> {
	match wear {
		Wear::Pristine => None,
		Wear::Trash if tool.is_damaged_by_wear() => Some(TRASH_CONDITION),
		Wear::Worn if tool.is_damaged_by_wear() => Some(worn_condition(tool.condition_max, rng)),
		Wear::Trash | Wear::Worn | Wear::Rotten | Wear::Plain => plain_condition(tool, rng),
	}
}

/// LT11: with the plain chance, a condition drawn uniformly from 1 to the maximum.
fn plain_condition(
	tool: ToolProfile,
	rng: &mut WorldRng,
) -> Option<i32> {
	if !tool.shows_condition || !rng.chance(PLAIN_WORN_CHANCE) {
		return None;
	}
	Some(whole_between(rng, 1, tool.condition_max))
}

/// LT14: condition 1 with the fitted chance, else the part of the maximum the smallest of three draws leaves, at least 1.
fn worn_condition(
	condition_max: i32,
	rng: &mut WorldRng,
) -> i32 {
	if rng.chance(WORN_ONE_LEFT_CHANCE) {
		return TRASH_CONDITION;
	}
	parts_begun(smallest_of_uniform(rng, WORN_SHARE_DRAWS), condition_max)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn hammer() -> ToolProfile {
		ToolProfile {
			condition_max: 10,
			hand_weapon: true,
			shows_condition: true,
		}
	}

	fn pistol() -> ToolProfile {
		ToolProfile {
			condition_max: 10,
			hand_weapon: true,
			shows_condition: false,
		}
	}

	fn share_of(
		tool: ToolProfile,
		wear: Wear,
		draws: usize,
		below_max: impl Fn(i32) -> bool,
	) -> f64 {
		let mut rng = WorldRng::from_seed(11);
		let hits = (0..draws)
			.filter(|_| condition_at_spawn(tool, wear, &mut rng).is_some_and(&below_max))
			.count();
		hits as f64 / draws as f64
	}

	#[test]
	fn a_plain_list_wears_only_items_that_show_their_condition_four_times_in_ten() {
		let share = share_of(hammer(), Wear::Plain, 20_000, |condition| condition < 10);
		assert!((share - 0.36).abs() < 0.02, "{share}");
		assert_eq!(share_of(pistol(), Wear::Plain, 2_000, |_| true), 0.0);
	}

	#[test]
	fn a_shop_list_leaves_the_maximum_and_a_trash_list_one() {
		assert_eq!(share_of(hammer(), Wear::Pristine, 1_000, |_| true), 0.0);
		assert_eq!(share_of(pistol(), Wear::Trash, 1_000, |condition| condition == 1), 1.0);
	}

	#[test]
	fn a_worn_list_damages_every_hand_weapon_and_leaves_close_to_half_at_condition_one() {
		let one = share_of(pistol(), Wear::Worn, 20_000, |condition| condition == 1);
		assert!((0.40..0.52).contains(&one), "{one}");
		assert!(share_of(pistol(), Wear::Worn, 2_000, |condition| condition < 10) > 0.995);
	}

	#[test]
	fn an_item_with_a_maximum_of_one_cannot_be_worn_below_it() {
		let single = ToolProfile {
			condition_max: 1,
			..hammer()
		};
		assert_eq!(share_of(single, Wear::Worn, 500, |condition| condition == 1), 1.0);
	}
}

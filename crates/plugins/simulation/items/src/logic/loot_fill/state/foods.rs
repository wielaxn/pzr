//! The age, cooking and hunger of a food a fill spawns (spec: sim/loot-spawning.md LT10, LT13 to LT16, LT19).

use pz_core::WorldRng;

use super::wear::Wear;
use crate::logic::loot_fill::tables::ListFlags;

// pzr:dev D520 the rot, stale, cooked, burnt and hunger-cut shares follow fitted chances drawn independently, not the original's mechanism
/// How often a list of a wear spoils what it spawns: the foods that come out rotten (age set to the age at which the food is rotten) and the foods that
/// come out stale (age set to the age at which it goes stale); the rest keep the age of the world.
#[derive(Debug, Clone, Copy)]
struct Spoiling {
	rotten: f64,
	stale: f64,
}

/// LT13 (measured: 497 types that can rot, 49,700 fills, 0.952 rotten; fitted: stale from the mean age over the 477 types that rot within 100 days,
/// less the 0.027 the same fit gives a list with no switch).
const TRASH_SPOILING: Spoiling = Spoiling {
	rotten: 0.952,
	stale: 0.015,
};
/// LT14 (measured 0.750 of 49,700 fills; stale fitted as above, 0.184 less 0.027).
const WORN_SPOILING: Spoiling = Spoiling {
	rotten: 0.75,
	stale: 0.157,
};
/// LT15 (measured 0.751 of 49,700 fills and 663 of 900 for apple, bread and steak; stale fitted, 0.241 less 0.027).
const ROTTEN_SPOILING: Spoiling = Spoiling {
	rotten: 0.75,
	stale: 0.214,
};

/// How a list cuts the hunger of a food to a quarter, a half or three quarters of its value: the chance by whether the food can rot, and how the cut
/// divides among the three amounts. Fitted from the mean hunger of each group of types against the script (worn 0.827 and 0.664, trash 0.745 and 0.448)
/// and the divisions of 300 apples and 300 breads in each list.
#[derive(Debug, Clone, Copy)]
struct HungerCut {
	chance_when_food_rots: f64,
	chance_when_food_keeps: f64,
	/// The chances of a quarter and of a half; the rest is three quarters.
	quarter_then_half: (f64, f64),
}

const TRASH_CUT: HungerCut = HungerCut {
	chance_when_food_rots: 0.404,
	chance_when_food_keeps: 0.875,
	quarter_then_half: (0.63, 0.275),
};
const WORN_CUT: HungerCut = HungerCut {
	chance_when_food_rots: 0.346,
	chance_when_food_keeps: 0.67,
	quarter_then_half: (0.34, 0.31),
};
const QUARTER: f32 = 0.25;
const HALF: f32 = 0.5;
const THREE_QUARTERS: f32 = 0.75;

/// LT16 (measured: 236 cookable foods, 23,600 fills each list): a cookable food of a trash list is cooked or burnt with these chances, of a worn list
/// with the others; the rest stay raw.
const TRASH_COOKING: (f64, f64) = (0.327, 0.334);
const WORN_COOKING: (f64, f64) = (0.234, 0.233);
/// LT16 (measured 0.249 of 248 types, 24,800 fills): a cookable food of a may-burn list is burnt; the rest are cooked.
const CAN_BURN_BURNT_CHANCE: f64 = 0.25;

/// What a food is, as far as the state rules ask.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FoodProfile {
	/// The script gives the age at which the food is rotten.
	pub can_rot: bool,
	pub stale_age_days: f32,
	pub rotten_age_days: f32,
	/// The script says it can be cooked and no other item is what cooking makes of it.
	pub cookable: bool,
	/// The script names vermin: a trash or worn list does not cook it.
	pub vermin: bool,
	/// The item spawns cooked.
	pub spawns_cooked: bool,
	/// The food is already cooked when it is made.
	pub already_cooked: bool,
}

/// What a spawned food is given; a field that is `None` stays as the item was made.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FoodState {
	pub age_days: Option<f32>,
	pub cooked: Option<bool>,
	pub burnt: Option<bool>,
	/// The share of the hunger value the food keeps.
	pub hunger_share: Option<f32>,
}

/// LT10, LT13 to LT16: the state of a food from a list with these switches in a world of this age.
pub fn food_at_spawn(
	food: FoodProfile,
	wear: Wear,
	flags: ListFlags,
	world_age_days: f32,
	rng: &mut WorldRng,
) -> FoodState {
	let mut state = FoodState {
		age_days: Some(world_age_days),
		..FoodState::default()
	};
	if food.spawns_cooked && food.cookable {
		state.cooked = Some(true);
	}
	if wear == Wear::Pristine {
		return state;
	}
	if food.can_rot {
		state.age_days = Some(aged(food, wear, world_age_days, rng));
	}
	apply_cooking(&mut state, food, wear, flags, rng);
	let cooked = state.cooked.unwrap_or(food.already_cooked);
	if cooked || !food.cookable {
		state.hunger_share = hunger_cut(food, wear, rng);
	}
	state
}

/// LT13 to LT15: the age the list's spoiling gives the food, never younger than the world.
fn aged(
	food: FoodProfile,
	wear: Wear,
	world_age_days: f32,
	rng: &mut WorldRng,
) -> f32 {
	let spoiling = match wear {
		Wear::Trash => TRASH_SPOILING,
		Wear::Worn => WORN_SPOILING,
		Wear::Rotten => ROTTEN_SPOILING,
		Wear::Plain | Wear::Pristine => return world_age_days,
	};
	let draw = rng.unit_f64();
	let can_go_stale = food.stale_age_days < food.rotten_age_days;
	let age = if draw < spoiling.rotten {
		food.rotten_age_days
	} else if can_go_stale && draw < spoiling.rotten + spoiling.stale {
		food.stale_age_days
	} else {
		world_age_days
	};
	age.max(world_age_days)
}

/// LT16: cooking and burning by the list's switches; the cook and may-burn switches outrank a trash or worn list.
fn apply_cooking(
	state: &mut FoodState,
	food: FoodProfile,
	wear: Wear,
	flags: ListFlags,
	rng: &mut WorldRng,
) {
	if !food.cookable {
		return;
	}
	if flags.cook_food {
		state.cooked = Some(true);
		return;
	}
	if flags.can_burn {
		let burnt = rng.chance(CAN_BURN_BURNT_CHANCE);
		state.burnt = Some(burnt);
		state.cooked = Some(!burnt || food.spawns_cooked);
		return;
	}
	let (cooked, burnt) = match wear {
		Wear::Trash => TRASH_COOKING,
		Wear::Worn => WORN_COOKING,
		Wear::Rotten | Wear::Plain | Wear::Pristine => return,
	};
	if food.vermin {
		return;
	}
	let draw = rng.unit_f64();
	state.cooked = Some(draw < cooked || food.spawns_cooked);
	state.burnt = Some(draw >= cooked && draw < cooked + burnt);
}

/// LT13, LT14: the share of its hunger value a food keeps when the list cuts it.
fn hunger_cut(
	food: FoodProfile,
	wear: Wear,
	rng: &mut WorldRng,
) -> Option<f32> {
	let cut = match wear {
		Wear::Trash => TRASH_CUT,
		Wear::Worn => WORN_CUT,
		Wear::Rotten | Wear::Plain | Wear::Pristine => return None,
	};
	let chance = if food.can_rot {
		cut.chance_when_food_rots
	} else {
		cut.chance_when_food_keeps
	};
	if !rng.chance(chance) {
		return None;
	}
	let draw = rng.unit_f64();
	let (quarter, half) = cut.quarter_then_half;
	Some(if draw < quarter {
		QUARTER
	} else if draw < quarter + half {
		HALF
	} else {
		THREE_QUARTERS
	})
}

#[cfg(test)]
mod tests {
	use super::*;

	fn apple() -> FoodProfile {
		FoodProfile {
			can_rot: true,
			stale_age_days: 5.0,
			rotten_age_days: 8.0,
			cookable: false,
			vermin: false,
			spawns_cooked: false,
			already_cooked: false,
		}
	}

	fn steak() -> FoodProfile {
		FoodProfile {
			can_rot: true,
			stale_age_days: 2.0,
			rotten_age_days: 4.0,
			cookable: true,
			vermin: false,
			spawns_cooked: false,
			already_cooked: false,
		}
	}

	fn states(
		food: FoodProfile,
		wear: Wear,
		flags: ListFlags,
	) -> Vec<FoodState> {
		let mut rng = WorldRng::from_seed(21);
		(0..10_000).map(|_| food_at_spawn(food, wear, flags, 0.125, &mut rng)).collect()
	}

	fn share(
		all: &[FoodState],
		test: impl Fn(&FoodState) -> bool,
	) -> f64 {
		all.iter().filter(|state| test(state)).count() as f64 / all.len() as f64
	}

	#[test]
	fn a_plain_food_has_the_age_of_the_world_and_nothing_else() {
		let all = states(apple(), Wear::Plain, ListFlags::default());
		assert!(all.iter().all(|state| state.age_days == Some(0.125)));
		assert!(all.iter().all(|state| state.cooked.is_none() && state.hunger_share.is_none()));
	}

	#[test]
	fn a_trash_list_rots_nearly_every_food_and_a_rotten_list_three_in_four() {
		let trash = states(apple(), Wear::Trash, ListFlags::default());
		assert!((share(&trash, |s| s.age_days == Some(8.0)) - 0.952).abs() < 0.02);
		let rotten = states(apple(), Wear::Rotten, ListFlags::default());
		assert!((share(&rotten, |s| s.age_days == Some(8.0)) - 0.75).abs() < 0.02);
		assert!((share(&rotten, |s| s.age_days == Some(5.0)) - 0.214).abs() < 0.02);
	}

	#[test]
	fn a_shop_list_leaves_the_food_with_the_world_age_only() {
		let all = states(apple(), Wear::Pristine, ListFlags::default());
		assert!(all.iter().all(|state| *state
			== FoodState {
				age_days: Some(0.125),
				..FoodState::default()
			}));
	}

	#[test]
	fn a_food_that_cannot_rot_keeps_its_age_whatever_the_list() {
		let tinned = FoodProfile {
			can_rot: false,
			..apple()
		};
		let all = states(tinned, Wear::Trash, ListFlags::default());
		assert!(all.iter().all(|state| state.age_days == Some(0.125)));
	}

	#[test]
	fn a_cook_list_cooks_a_cookable_food_and_a_may_burn_list_burns_one_in_four() {
		let cook = ListFlags {
			cook_food: true,
			..ListFlags::default()
		};
		let all = states(steak(), Wear::Plain, cook);
		assert!(all.iter().all(|state| state.cooked == Some(true)));
		let burn = ListFlags {
			can_burn: true,
			..ListFlags::default()
		};
		let all = states(steak(), Wear::Plain, burn);
		assert!((share(&all, |s| s.burnt == Some(true)) - 0.25).abs() < 0.02);
		assert!(all.iter().all(|state| state.burnt == Some(true) || state.cooked == Some(true)));
	}

	#[test]
	fn a_cook_list_does_not_cook_a_food_that_cannot_be_cooked() {
		let cook = ListFlags {
			cook_food: true,
			..ListFlags::default()
		};
		let all = states(apple(), Wear::Plain, cook);
		assert!(all.iter().all(|state| state.cooked.is_none()));
	}

	#[test]
	fn only_a_cooked_cookable_food_has_its_hunger_cut() {
		let all = states(steak(), Wear::Trash, ListFlags::default());
		assert!(all.iter().all(|state| state.hunger_share.is_none() || state.cooked == Some(true)));
		assert!(all.iter().any(|state| state.hunger_share.is_some()));
		let apples = states(apple(), Wear::Trash, ListFlags::default());
		assert!((share(&apples, |s| s.hunger_share.is_some()) - 0.404).abs() < 0.02);
	}
}

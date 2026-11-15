//! The condition and wetness of a piece of clothing a fill spawns (spec: sim/loot-spawning.md LT13, LT14, LT15, LT19).

use pz_core::WorldRng;

use super::draws::whole_between;
use super::wear::Wear;

// pzr:dev D520 the torn and wet shares of clothing follow fitted chances and set the condition only, with no holes, patches or dirt
/// LT13 (fitted: 864 types that can be torn, 86,400 fills, 0.598 below the maximum, mean 0.706 of it): the chance that a trash list tears a piece of
/// clothing.
const TRASH_TORN_CHANCE: f64 = 0.6;
/// LT14, LT15 (fitted: 864 types, 86,400 fills, 0.199 and 0.195): the chance that a worn or a rotten list tears a piece of clothing.
const WORN_TORN_CHANCE: f64 = 0.2;
/// LT13 (fitted: 1,395 types, 139,500 fills, mean wetness 10.9): the chance that a trash list wets a piece of clothing; the wetness is uniform from 0 to
/// the most it can be.
const TRASH_WET_CHANCE: f64 = 0.22;
/// The wetness of a soaked piece of clothing, as a percent.
const MOST_WET: f64 = 100.0;

/// What a piece of clothing is, as far as the state rules ask.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClothingProfile {
	pub condition_max: i32,
	/// LT13: the script names a blood location, so the piece can be torn; the cosmetic and accessory pieces cannot.
	pub can_be_torn: bool,
}

/// What a spawned piece of clothing is given.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ClothingState {
	pub condition: Option<i32>,
	pub wetness: Option<f32>,
}

/// The state of a piece of clothing from a list of this wear.
pub fn clothing_at_spawn(
	clothing: ClothingProfile,
	wear: Wear,
	rng: &mut WorldRng,
) -> ClothingState {
	let torn_chance = match wear {
		Wear::Trash => TRASH_TORN_CHANCE,
		Wear::Worn | Wear::Rotten => WORN_TORN_CHANCE,
		Wear::Plain | Wear::Pristine => return ClothingState::default(),
	};
	ClothingState {
		condition: torn_condition(clothing, torn_chance, rng),
		wetness: (wear == Wear::Trash).then(|| wetness_of_trash(rng)).flatten(),
	}
}

/// LT13, LT14: with the list's chance, a condition uniform from 1 to one below the maximum.
fn torn_condition(
	clothing: ClothingProfile,
	chance: f64,
	rng: &mut WorldRng,
) -> Option<i32> {
	if !clothing.can_be_torn || clothing.condition_max < 2 || !rng.chance(chance) {
		return None;
	}
	Some(whole_between(rng, 1, clothing.condition_max - 1))
}

fn wetness_of_trash(rng: &mut WorldRng) -> Option<f32> {
	rng.chance(TRASH_WET_CHANCE).then(|| (rng.unit_f64() * MOST_WET) as f32)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn jacket() -> ClothingProfile {
		ClothingProfile {
			condition_max: 10,
			can_be_torn: true,
		}
	}

	fn torn_share(
		clothing: ClothingProfile,
		wear: Wear,
	) -> f64 {
		let mut rng = WorldRng::from_seed(3);
		let torn = (0..20_000)
			.filter(|_| clothing_at_spawn(clothing, wear, &mut rng).condition.is_some())
			.count();
		torn as f64 / 20_000.0
	}

	#[test]
	fn trash_tears_six_in_ten_and_worn_and_rotten_lists_two_in_ten() {
		assert!((torn_share(jacket(), Wear::Trash) - 0.6).abs() < 0.02);
		assert!((torn_share(jacket(), Wear::Worn) - 0.2).abs() < 0.02);
		assert!((torn_share(jacket(), Wear::Rotten) - 0.2).abs() < 0.02);
	}

	#[test]
	fn plain_and_shop_lists_leave_clothing_whole_and_dry() {
		assert_eq!(torn_share(jacket(), Wear::Plain), 0.0);
		assert_eq!(torn_share(jacket(), Wear::Pristine), 0.0);
	}

	#[test]
	fn a_piece_with_no_blood_location_is_not_torn_but_is_wet_in_a_trash_list() {
		let hat = ClothingProfile {
			can_be_torn: false,
			..jacket()
		};
		assert_eq!(torn_share(hat, Wear::Trash), 0.0);
		let mut rng = WorldRng::from_seed(1);
		let wet = (0..5_000)
			.filter(|_| clothing_at_spawn(hat, Wear::Trash, &mut rng).wetness.is_some())
			.count();
		assert!((wet as f64 / 5_000.0 - 0.22).abs() < 0.03);
	}
}

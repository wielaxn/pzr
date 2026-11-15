//! Poisonous wild food (spec: sim/eating.md E7): in one world exactly one kind of generic berry and one kind of generic mushroom carry poison.

use pz_core::WorldRng;

/// The generic berries and mushrooms of the game, numbered from 1 in their names.
const BERRY_KINDS: u64 = 5;
const MUSHROOM_KINDS: u64 = 7;
const BERRY_NAME: &str = "BerryGeneric";
const MUSHROOM_NAME: &str = "MushroomGeneric";
/// E7: the poison power of the poisonous berry and of the poisonous mushroom.
const BERRY_POISON_POWER: f32 = 5.0;
const MUSHROOM_POISON_POWER: f32 = 10.0;

// pzr:dev D425 the poisonous berry and mushroom of a world come from a stream of our own (the stock's draw is not reproduced) and the poison detection level of wild food is not kept
/// Which berry and which mushroom of this world are poisonous, drawn once when the world is made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WildFoodPoison {
	berry: u64,
	mushroom: u64,
}

impl WildFoodPoison {
	/// The kinds of a world: one berry of five, one mushroom of seven.
	pub fn draw(rng: &mut WorldRng) -> WildFoodPoison {
		WildFoodPoison {
			berry: 1 + rng.below(BERRY_KINDS),
			mushroom: 1 + rng.below(MUSHROOM_KINDS),
		}
	}

	/// The poison power a new food of this item name has in this world: 5 for the poisonous berry, 10 for the poisonous mushroom and the
	/// script's value (the second argument) for every other food, the ivy berries and the other generic kinds included, which E7 gives 0.
	pub fn power_of(
		&self,
		item_name: &str,
		script_power: f32,
	) -> f32 {
		if let Some(kind) = numbered(item_name, BERRY_NAME) {
			return if kind == self.berry {
				BERRY_POISON_POWER
			} else {
				0.0
			};
		}
		if let Some(kind) = numbered(item_name, MUSHROOM_NAME) {
			return if kind == self.mushroom {
				MUSHROOM_POISON_POWER
			} else {
				0.0
			};
		}
		script_power
	}
}

/// The number at the end of `name` after `prefix` (`BerryGeneric3` gives 3).
fn numbered(
	name: &str,
	prefix: &str,
) -> Option<u64> {
	name.strip_prefix(prefix)?.parse().ok()
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn exactly_one_berry_and_one_mushroom_are_poisonous() {
		let world = WildFoodPoison {
			berry: 3,
			mushroom: 1,
		};
		let berries: Vec<f32> =
			(1..=5).map(|n| world.power_of(&format!("BerryGeneric{n}"), 0.0)).collect();
		assert_eq!(berries, [0.0, 0.0, 5.0, 0.0, 0.0]);
		let mushrooms: Vec<f32> =
			(1..=7).map(|n| world.power_of(&format!("MushroomGeneric{n}"), 0.0)).collect();
		assert_eq!(mushrooms, [10.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
	}

	#[test]
	fn other_foods_keep_the_power_their_script_gives() {
		let world = WildFoodPoison {
			berry: 1,
			mushroom: 1,
		};
		assert_eq!(world.power_of("BerryPoisonIvy", 0.0), 0.0);
		assert_eq!(world.power_of("Millipede", 1.0), 1.0);
	}

	#[test]
	fn the_draw_covers_every_kind_over_many_worlds() {
		let mut rng = WorldRng::from_seed(7);
		let draws: Vec<WildFoodPoison> = (0..400).map(|_| WildFoodPoison::draw(&mut rng)).collect();
		assert!((1..=5).all(|kind| draws.iter().any(|w| w.berry == kind)));
		assert!((1..=7).all(|kind| draws.iter().any(|w| w.mushroom == kind)));
	}
}

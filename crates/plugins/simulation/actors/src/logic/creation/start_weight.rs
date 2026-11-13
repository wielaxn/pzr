//! The body weight a new character starts at (spec/sim/player-creation.md PS6).

/// PS6: the weight of a character without a weight trait, in kilograms.
pub const DEFAULT_WEIGHT_KG: f32 = 80.0;
/// PS6: the calories of a new character.
pub const START_CALORIES: f32 = 800.0;

/// PS6: the traits that set the weight, in the order they are checked; the last one the character has wins.
const WEIGHT_TRAITS: [(&str, f32); 5] = [
	("base:emaciated", 50.0),
	("base:very underweight", 60.0),
	("base:underweight", 70.0),
	("base:overweight", 95.0),
	("base:obese", 105.0),
];

/// PS6: the start weight for the traits of the list the character was made with.
pub fn start_weight<S: AsRef<str>>(traits: &[S]) -> f32 {
	let has = |id: &str| traits.iter().any(|held| held.as_ref() == id);
	WEIGHT_TRAITS.iter().rfind(|(id, _)| has(id)).map_or(DEFAULT_WEIGHT_KG, |(_, weight)| *weight)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_character_without_weight_traits_weighs_eighty_kilograms() {
		assert_eq!(start_weight(&["base:handy"]), 80.0);
	}

	#[test]
	fn the_later_weight_trait_in_the_check_order_wins() {
		assert_eq!(start_weight(&["base:obese", "base:underweight"]), 105.0);
		assert_eq!(start_weight(&["base:emaciated", "base:underweight"]), 70.0);
	}
}

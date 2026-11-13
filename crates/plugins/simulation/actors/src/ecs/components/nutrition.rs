//! The body weight and calories of a character (spec/sim/player-creation.md PS6, PX2).

use crate::logic::creation::start_weight::{DEFAULT_WEIGHT_KG, START_CALORIES};

// pzr:dev D306 weight and calories hold their start values: eating and exercise do not change them (the nutrition rules are a later step of the body)
/// What a character weighs and how many calories its body holds. The rules that move them with food and exercise are a later step of the body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Nutrition {
	pub weight_kg: f32,
	pub calories: f32,
}

impl Default for Nutrition {
	fn default() -> Self {
		Nutrition {
			weight_kg: DEFAULT_WEIGHT_KG,
			calories: START_CALORIES,
		}
	}
}

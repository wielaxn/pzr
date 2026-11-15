//! The body weight and the nutrition counters of a character (spec/sim/player-creation.md PS6, PX2; eating.md E3).

use crate::logic::creation::start_weight::{DEFAULT_WEIGHT_KG, START_CALORIES};

// pzr:dev D306 weight and the counters hold their start values except for what eating adds: time and exercise do not change them (the nutrition rules are a later step of the body)
/// What a character weighs and what its body holds. Eating raises the counters; the rules that lower them over time and move the weight
/// are a later step of the body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Nutrition {
	pub weight_kg: f32,
	pub calories: f32,
	pub lipids: f32,
	pub carbohydrates: f32,
	pub proteins: f32,
}

impl Default for Nutrition {
	fn default() -> Self {
		Nutrition {
			weight_kg: DEFAULT_WEIGHT_KG,
			calories: START_CALORIES,
			lipids: 0.0,
			carbohydrates: 0.0,
			proteins: 0.0,
		}
	}
}

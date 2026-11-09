//! The base speed of a character as it stands now (spec movement-combat V1).

use crate::logic::body_parts::Injuries;
use crate::logic::moodles::{MoodleType, Moodles};
use crate::logic::movement::{BaseSpeedInputs, base_speed};
use crate::logic::traits::{Trait, TraitSet};

/// `calculateBaseSpeed`: the base speed of a character as it stands now (the added pain after every decrease so far).
pub fn current_base_speed(
	moodles: &Moodles,
	traits: &TraitSet,
	injuries: &Injuries,
	gear_factor: f32,
) -> f32 {
	base_speed(&BaseSpeedInputs {
		endurance_level: moodles.level(MoodleType::Endurance),
		heavy_load_level: moodles.level(MoodleType::HeavyLoad),
		panic_level: moodles.level(MoodleType::Panic),
		adrenaline_junkie: traits.has(Trait::AdrenalineJunkie),
		gear_factor,
		ground_penalty: 0.0,
		injuries,
	})
}

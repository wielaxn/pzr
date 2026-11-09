//! Movement stage: the walk, run, walk-injury and idle speed variables (spec movement-combat V1 to V12).

use pz_entities::{Query, Res};
use pz_items::inventory::ItemStore;

use crate::ecs::components::character::{Inventory, Surroundings};
use crate::ecs::components::skills::Skills;
use crate::logic::body_parts::Injuries;
use crate::logic::moodles::{MoodleType, Moodles};
use crate::logic::movement::{
	Movement, MovementQuirks, SpeedInputs, gear_factors, speed_variables,
};
use crate::logic::perks::Perk;
use crate::logic::traits::{Trait, TraitSet};

type SpeedParts<'a> = (
	&'a mut Movement,
	&'a Injuries,
	&'a Moodles,
	&'a TraitSet,
	&'a Skills,
	&'a Inventory,
	&'a Surroundings,
);

/// Works out every character's speed variables and gear factors from the character as it stands, with the added pain not yet fallen.
pub fn set_speed_variables(
	items: Res<ItemStore>,
	quirks: Res<MovementQuirks>,
	mut characters: Query<SpeedParts<'_>>,
) {
	for (movement, injuries, moodles, traits, skills, inventory, surroundings) in characters.iter()
	{
		let gear = gear_factors(&items, inventory.container);
		let inputs = SpeedInputs {
			endurance_level: moodles.level(MoodleType::Endurance),
			heavy_load_level: moodles.level(MoodleType::HeavyLoad),
			panic_level: moodles.level(MoodleType::Panic),
			adrenaline_junkie: traits.has(Trait::AdrenalineJunkie),
			sprinting_level: skills.level(Perk::Sprinting),
			gear,
			ground_penalty: surroundings.ground_speed_penalty,
			injuries,
		};
		let variables = speed_variables(&inputs, &quirks);
		*movement = Movement {
			variables,
			gear,
		};
	}
}

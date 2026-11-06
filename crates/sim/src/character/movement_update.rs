//! The Movement phase: one update of every character's speed variables (spec movement-combat V1 to V12).
//!
//! Runs after the Characters phase, so it reads the moodle levels that phase just refreshed (the levels of the
//! statistics at the start of the update, which are the previous update's end state). Per character, in entity order:
//! a short deep-wound time is raised (V6), the variables are worked out from the character as it stands, and only then
//! the added pain falls (V7), so the variables of an update see the pain before that update's decrease.

use pz_actors::body_parts::Injuries;
use pz_actors::moodles::{MoodleType, Moodles};
use pz_actors::movement::{
	BaseSpeedInputs, Movement, MovementQuirks, SpeedInputs, base_speed, gear_factors,
	speed_variables,
};
use pz_actors::perks::Perk;
use pz_actors::traits::{Trait, TraitSet};
use pz_entities::{Entities, Entity, EntityId};
use pz_items::inventory::ItemStore;

use super::update::mark_changed;
use super::{Inventory, Skills};
use crate::context::PhaseContext;

/// What a movement update reads besides the character.
pub(crate) struct MovementInputs<'a> {
	/// The raw multiplier of this update (the pain decay scales with it).
	pub raw_multiplier: f64,
	pub quirks: &'a MovementQuirks,
}

/// The Movement phase.
pub fn movement_phase(ctx: &mut PhaseContext<'_>) {
	let inputs = MovementInputs {
		raw_multiplier: ctx.raw_multiplier,
		quirks: ctx.movement_quirks,
	};
	let changed = update_movements(ctx.entities, ctx.items, &inputs, None);
	mark_changed(ctx.entities, ctx.dirty, &changed);
}

/// The components a movement update reads and writes.
struct MovementParts<'a> {
	movement: &'a mut Movement,
	injuries: &'a mut Injuries,
	moodles: &'a Moodles,
	traits: &'a TraitSet,
	skills: &'a Skills,
	inventory: &'a Inventory,
}

/// Updates every character's speed variables, or only `only`'s, once. Returns the characters whose variables or
/// injuries changed, in update order.
pub(crate) fn update_movements(
	entities: &mut Entities,
	items: &ItemStore,
	inputs: &MovementInputs<'_>,
	only: Option<EntityId>,
) -> Vec<EntityId> {
	let mut changed = Vec::new();
	let characters = entities.query_mut::<(
		Entity,
		&mut Movement,
		&mut Injuries,
		&Moodles,
		&TraitSet,
		&Skills,
		&Inventory,
	)>();
	for (id, movement, injuries, moodles, traits, skills, inventory) in characters {
		if only.is_some_and(|wanted| wanted != id) {
			continue;
		}
		let parts = MovementParts {
			movement,
			injuries,
			moodles,
			traits,
			skills,
			inventory,
		};
		if update_movement(parts, items, inputs) {
			changed.push(id);
		}
	}
	changed
}

fn update_movement(
	parts: MovementParts<'_>,
	items: &ItemStore,
	inputs: &MovementInputs<'_>,
) -> bool {
	let before = (*parts.movement, parts.injuries.clone());
	parts.injuries.raise_short_deep_wounds();
	let gear = gear_factors(items, parts.inventory.container);
	let speed_inputs = SpeedInputs {
		endurance_level: parts.moodles.level(MoodleType::Endurance),
		heavy_load_level: parts.moodles.level(MoodleType::HeavyLoad),
		panic_level: parts.moodles.level(MoodleType::Panic),
		adrenaline_junkie: parts.traits.has(Trait::AdrenalineJunkie),
		sprinting_level: parts.skills.level(Perk::Sprinting),
		gear,
		injuries: parts.injuries,
	};
	let variables = speed_variables(&speed_inputs, inputs.quirks);
	*parts.movement = Movement { variables, gear };
	parts
		.injuries
		.decay_added_pain(inputs.raw_multiplier as f32);
	before != (*parts.movement, parts.injuries.clone())
}

/// `calculateBaseSpeed`: the base speed of a character as it stands now (the added pain after every decrease so far).
pub(crate) fn current_base_speed(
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
		injuries,
	})
}

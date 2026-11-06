//! The Characters phase: one update of every character's body, moodles and carrying capacity (spec body-skills
//! B0 to B7, M1, S1).
//!
//! One update of one character, in this order: the maximum carried weight from Strength and the previous update's
//! moodles (S1), the moodle levels from the statistics as they stand (M1), the weight those moodles take off the next
//! maximum, then the statistics move (B7). Characters are updated in entity order, so a run is repeatable. A
//! character whose statistics, moodles or carrying capacity changed is marked for replication.

use pz_actors::body_rates::{BodyConditions, update_body_stats_with};
use pz_actors::carrying::{max_carry_weight, moodle_weight_reduction};
use pz_actors::moodles::Moodles;
use pz_actors::movement::heavy_load_level;
use pz_actors::perks::Perk;
use pz_actors::stats::BodyStats;
use pz_actors::traits::TraitSet;
use pz_actors::tunables::Tunables as BodyTunables;
use pz_entities::{DirtySets, Entities, Entity, EntityId};
use pz_items::inventory::ItemStore;

use super::{CarryState, Inventory, Skills, Surroundings};
use crate::context::PhaseContext;
use crate::options::SimOptions;

/// What an update of a character reads besides the character.
pub(crate) struct UpdateInputs<'a> {
	/// The raw multiplier of this update (B0, `m`).
	pub raw_multiplier: f64,
	/// The length of a game day in real minutes.
	pub day_length_minutes: f64,
	pub options: &'a SimOptions,
	pub rates: &'a BodyTunables,
}

/// The Characters phase.
pub fn characters_phase(ctx: &mut PhaseContext<'_>) {
	let inputs = UpdateInputs {
		raw_multiplier: ctx.raw_multiplier,
		day_length_minutes: ctx.clock.minutes_per_day(),
		options: ctx.options,
		rates: &ctx.tunables.body,
	};
	let changed = update_characters(ctx.entities, ctx.items, &inputs, None);
	mark_changed(ctx.entities, ctx.dirty, &changed);
}

/// Updates every character, or only `only`, once. Returns the characters that changed, in update order.
pub(crate) fn update_characters(
	entities: &mut Entities,
	items: &mut ItemStore,
	inputs: &UpdateInputs<'_>,
	only: Option<EntityId>,
) -> Vec<EntityId> {
	let mut changed = Vec::new();
	let characters = entities.query_mut::<(
		Entity,
		&mut BodyStats,
		&mut Moodles,
		&TraitSet,
		&Skills,
		&mut CarryState,
		&Surroundings,
		&Inventory,
	)>();
	for (id, stats, moodles, traits, skills, carry, surroundings, inventory) in characters {
		if only.is_some_and(|wanted| wanted != id) {
			continue;
		}
		let character = CharacterParts {
			stats,
			moodles,
			traits,
			skills,
			carry,
			in_room: surroundings.in_room,
			inventory,
		};
		if update_character(character, items, inputs) {
			changed.push(id);
		}
	}
	changed
}

/// The components one update reads and writes.
struct CharacterParts<'a> {
	stats: &'a mut BodyStats,
	moodles: &'a mut Moodles,
	traits: &'a TraitSet,
	skills: &'a Skills,
	carry: &'a mut CarryState,
	in_room: bool,
	inventory: &'a Inventory,
}

/// One update of one character; true when anything the clients see changed.
fn update_character(
	mut character: CharacterParts<'_>,
	items: &mut ItemStore,
	inputs: &UpdateInputs<'_>,
) -> bool {
	let before = (
		character.stats.clone(),
		character.moodles.clone(),
		*character.carry,
		items.max_weight(character.inventory.container),
	);
	set_max_carried_weight(&character, items);
	character.moodles.refresh(character.stats);
	set_heavy_load_level(&mut character, items);
	character.carry.last_moodle_reduction = moodle_weight_reduction(character.moodles);
	let conditions = body_conditions(inputs, character.in_room);
	update_body_stats_with(
		character.stats,
		*character.traits,
		&conditions,
		inputs.rates,
	);
	let after = (
		character.stats.clone(),
		character.moodles.clone(),
		*character.carry,
		items.max_weight(character.inventory.container),
	);
	before != after
}

/// S1: the most the character can carry now, from Strength and the previous update's moodle reductions.
fn set_max_carried_weight(character: &CharacterParts<'_>, items: &mut ItemStore) {
	let strength = character.skills.level(Perk::Strength);
	let max_weight = max_carry_weight(
		strength,
		character.carry.last_moodle_reduction,
		character.carry.carry_factor,
	);
	items.set_character_max_weight(character.inventory.container, max_weight as f32);
}

/// Movement-combat V1: the heavy-load moodle follows the carried weight against the carrying limit just set.
fn set_heavy_load_level(character: &mut CharacterParts<'_>, items: &ItemStore) {
	let container = character.inventory.container;
	let level = heavy_load_level(items.carried_weight(container), items.max_weight(container));
	character.moodles.set_heavy_load_level(level);
}

fn body_conditions(inputs: &UpdateInputs<'_>, in_room: bool) -> BodyConditions {
	BodyConditions {
		multiplier: inputs.raw_multiplier as f32,
		day_length_minutes: inputs.day_length_minutes,
		stats_decrease: inputs.options.stats_decrease,
		sleep_rules: inputs.options.sleep_rules,
		in_room,
	}
}

/// Marks the characters that changed, by handle, for replication.
pub(crate) fn mark_changed(entities: &Entities, dirty: &mut DirtySets, changed: &[EntityId]) {
	for &id in changed {
		if let Ok(handle) = entities.handle_of(id) {
			dirty.mark(handle);
		}
	}
}

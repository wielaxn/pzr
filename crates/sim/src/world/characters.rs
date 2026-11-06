//! Characters of a world: spawning and removing them, changing them between ticks, and updating one on request.
//!
//! Every method that changes a character marks it for replication. Reading goes through [`World::entities`] (the
//! components are public types of `pz-actors` and this crate) or the small readers below.

use pz_actors::carrying::strength_weight_modifier;
use pz_actors::experience::ProfessionBoosts;
use pz_actors::moodles::MoodleType;
use pz_actors::perks::Perk;
use pz_actors::stats::Stat;
use pz_actors::traits::{Trait, TraitSet};
use pz_entities::{Handle, PlayerKind};
use pz_items::inventory::{CharacterTraits, ContainerId};

use super::World;
use crate::character::update::{UpdateInputs, mark_changed, update_characters};
use crate::character::{CharacterSpec, Inventory, Skills, capacity_traits, new_character};
use crate::error::SimError;
use pz_actors::moodles::Moodles;
use pz_actors::stats::BodyStats;

impl World {
	/// Spawns a character between ticks and returns its handle. Its inventory is a new container in the item store.
	pub fn spawn_character(&mut self, spec: CharacterSpec) -> Handle {
		let bundle = new_character(&mut self.state.items, spec);
		let handle = self.state.entities.spawn::<PlayerKind, _>(bundle);
		self.state.dirty.mark(handle);
		handle
	}

	/// Removes a character at once, between ticks. Its handle is stale afterwards. The inventory container and the
	/// items in it stay in the item store (the store has no way to drop them yet).
	pub fn despawn_character(&mut self, handle: Handle) -> Result<(), SimError> {
		self.state.entities.despawn_handle(handle)?;
		Ok(())
	}

	/// One update of one character with the current multiplier, as the character's own update call does it: the
	/// body, moodles and carrying capacity move, then the speed variables are set (movement-combat V1 to V12); the
	/// clock does not move. Ticks do this for every character in the Characters and Movement phases.
	pub fn update_character(&mut self, handle: Handle) -> Result<(), SimError> {
		let id = self.state.entities.resolve(handle)?;
		let state = &mut self.state;
		let inputs = UpdateInputs {
			raw_multiplier: state.pacing.raw(),
			day_length_minutes: state.clock.minutes_per_day(),
			options: &state.options,
			rates: &state.tunables.body,
		};
		let changed = update_characters(&mut state.entities, &mut state.items, &inputs, Some(id));
		mark_changed(&state.entities, &mut state.dirty, &changed);
		self.update_movement(handle)
	}

	/// The value of a body statistic.
	pub fn stat(&self, handle: Handle, stat: Stat) -> Result<f32, SimError> {
		Ok(self
			.state
			.entities
			.get_by_handle::<BodyStats>(handle)?
			.get(stat))
	}

	/// Sets a body statistic, limited to its range.
	pub fn set_stat(&mut self, handle: Handle, stat: Stat, value: f64) -> Result<(), SimError> {
		self.state
			.entities
			.get_mut_by_handle::<BodyStats>(handle)?
			.set(stat, value);
		self.state.dirty.mark(handle);
		Ok(())
	}

	/// The level of a moodle as of the last update.
	pub fn moodle_level(&self, handle: Handle, moodle: MoodleType) -> Result<u8, SimError> {
		Ok(self
			.state
			.entities
			.get_by_handle::<Moodles>(handle)?
			.level(moodle))
	}

	/// Gives the character a trait.
	pub fn add_trait(&mut self, handle: Handle, which: Trait) -> Result<(), SimError> {
		self.state
			.entities
			.get_mut_by_handle::<TraitSet>(handle)?
			.add(which);
		self.state.dirty.mark(handle);
		Ok(())
	}

	/// The traits that change how much a bag holds, for the container rules.
	pub fn capacity_traits(&self, handle: Handle) -> Result<CharacterTraits, SimError> {
		let traits = *self.state.entities.get_by_handle::<TraitSet>(handle)?;
		Ok(capacity_traits(traits))
	}

	/// The character's inventory container.
	pub fn inventory_of(&self, handle: Handle) -> Result<ContainerId, SimError> {
		Ok(self
			.state
			.entities
			.get_by_handle::<Inventory>(handle)?
			.container)
	}

	/// The level of one of the character's skills.
	pub fn perk_level(&self, handle: Handle, perk: Perk) -> Result<u8, SimError> {
		Ok(self
			.state
			.entities
			.get_by_handle::<Skills>(handle)?
			.level(perk))
	}

	/// The experience points of one of the character's skills.
	pub fn experience_points(&self, handle: Handle, perk: Perk) -> Result<f32, SimError> {
		Ok(self
			.state
			.entities
			.get_by_handle::<Skills>(handle)?
			.points(perk))
	}

	/// Sets a skill's level without touching its experience (a debug call).
	pub fn set_perk_level_debug(
		&mut self,
		handle: Handle,
		perk: Perk,
		level: u8,
	) -> Result<(), SimError> {
		self.state
			.entities
			.get_mut_by_handle::<Skills>(handle)?
			.set_level_debug(perk, level);
		self.state.dirty.mark(handle);
		Ok(())
	}

	/// Replaces the character's profession boosts.
	pub fn choose_profession(
		&mut self,
		handle: Handle,
		profession: ProfessionBoosts,
	) -> Result<(), SimError> {
		self.state
			.entities
			.get_mut_by_handle::<Skills>(handle)?
			.set_profession(profession);
		self.state.dirty.mark(handle);
		Ok(())
	}

	/// Adds experience to one of the character's skills. With `boost` the amount is scaled by the profession, the
	/// character's traits and the sandbox multipliers (X2); without it the amount goes in as it is (X1).
	pub fn add_experience(
		&mut self,
		handle: Handle,
		perk: Perk,
		amount: f32,
		boost: bool,
	) -> Result<(), SimError> {
		let traits = *self.state.entities.get_by_handle::<TraitSet>(handle)?;
		let skills = self.state.entities.get_mut_by_handle::<Skills>(handle)?;
		if boost {
			skills.add_boosted(perk, amount, traits, &self.state.options.experience);
		} else {
			skills.add_plain(perk, amount);
		}
		self.state.dirty.mark(handle);
		Ok(())
	}

	/// S1: the most weight the character can carry, as of the last update (before any update, the new-character
	/// value of the item rules).
	pub fn max_carry_weight(&self, handle: Handle) -> Result<f32, SimError> {
		let inventory = self.inventory_of(handle)?;
		Ok(self.state.items.max_weight(inventory))
	}

	/// S1: the weight modifier of the character's Strength level.
	pub fn weight_modifier(&self, handle: Handle) -> Result<f32, SimError> {
		let strength = self.perk_level(handle, Perk::Strength)?;
		Ok(strength_weight_modifier(strength))
	}
}

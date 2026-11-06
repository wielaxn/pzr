//! Movement of a world's characters: the speed variables, the injuries of the body parts and what is worn
//! (spec `sim/movement-combat.md`, V1 to V12). The Movement phase updates them every tick; the methods here are the
//! plain functions the Lua boundary will call for one character.

use pz_actors::body_parts::Injuries;
use pz_actors::moodles::Moodles;
use pz_actors::movement::{Movement, gear_factors};
use pz_actors::traits::TraitSet;
use pz_entities::{ComponentRef, Handle};
use pz_items::inventory::ItemId;

use super::World;
use crate::character::Inventory;
use crate::character::movement_update::{MovementInputs, current_base_speed, update_movements};
use crate::character::update::mark_changed;
use crate::error::SimError;

impl World {
	/// One update of one character's speed variables, as the character's own update call does it after the body
	/// update (V1 to V12): a short deep-wound time is raised, the variables are set, then the added pain falls. Ticks
	/// do this for every character in the Movement phase.
	pub fn update_movement(&mut self, handle: Handle) -> Result<(), SimError> {
		let id = self.state.entities.resolve(handle)?;
		let state = &mut self.state;
		let inputs = MovementInputs {
			raw_multiplier: state.pacing.raw(),
			quirks: &state.movement_quirks,
		};
		let changed = update_movements(&mut state.entities, &state.items, &inputs, Some(id));
		mark_changed(&state.entities, &mut state.dirty, &changed);
		Ok(())
	}

	/// The speed variables and gear factors the character's last update set.
	pub fn movement(&self, handle: Handle) -> Result<Movement, SimError> {
		Ok(*self.state.entities.get_by_handle::<Movement>(handle)?)
	}

	/// `calculateBaseSpeed`: the base speed now, from the moodle levels and the added pain as they stand (V1), with
	/// the gear factors of the last update.
	pub fn calculate_base_speed(&self, handle: Handle) -> Result<f32, SimError> {
		let entities = &self.state.entities;
		let gear = entities.get_by_handle::<Movement>(handle)?.gear;
		let moodles = entities.get_by_handle::<Moodles>(handle)?;
		let traits = entities.get_by_handle::<TraitSet>(handle)?;
		let injuries = entities.get_by_handle::<Injuries>(handle)?;
		Ok(current_base_speed(&moodles, &traits, &injuries, gear.full))
	}

	/// `updateSpeedModifiers`: works out the shoe and bag factors from what is worn now.
	pub fn update_speed_modifiers(&mut self, handle: Handle) -> Result<(), SimError> {
		let container = self
			.state
			.entities
			.get_by_handle::<Inventory>(handle)?
			.container;
		let gear = gear_factors(&self.state.items, container);
		self.state
			.entities
			.get_mut_by_handle::<Movement>(handle)?
			.gear = gear;
		self.state.dirty.mark(handle);
		Ok(())
	}

	/// The injuries of the character's body parts.
	pub fn injuries(&self, handle: Handle) -> Result<ComponentRef<'_, Injuries>, SimError> {
		Ok(self.state.entities.get_by_handle::<Injuries>(handle)?)
	}

	/// The injuries of the character's body parts, to change them. Marks the character for replication.
	pub fn injuries_mut(&mut self, handle: Handle) -> Result<&mut Injuries, SimError> {
		self.state.dirty.mark(handle);
		Ok(self.state.entities.get_mut_by_handle::<Injuries>(handle)?)
	}

	/// `setWornItem`: the character wears the item at a body location (`base:shoes`, `base:back`), replacing what
	/// was worn there.
	pub fn wear_item(
		&mut self,
		handle: Handle,
		location: &str,
		item: ItemId,
	) -> Result<(), SimError> {
		let container = self.inventory_of(handle)?;
		self.state.items.wear_at(container, location, item);
		self.state.dirty.mark(handle);
		Ok(())
	}
}

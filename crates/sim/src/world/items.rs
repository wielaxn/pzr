//! Items, containers and fluid containers of a world, and the clock-dependent item calls.

use std::sync::Arc;

use pz_items::environment::ItemEnvironment;
use pz_items::inventory::{ItemAcceptor, ItemId, ItemStore};

use super::World;
use crate::error::SimError;
use crate::fluids::{FluidTankId, FluidTanks};

impl World {
	/// Every item and container, for reading.
	pub fn items(&self) -> &ItemStore {
		&self.state.items
	}

	/// Every item and container, for setup and tests between ticks. Inside a tick, use the phase context.
	pub fn items_mut(&mut self) -> &mut ItemStore {
		&mut self.state.items
	}

	/// The item scripts and fluids this world makes items from.
	pub fn item_data(&self) -> Result<Arc<ItemEnvironment>, SimError> {
		self.state.item_data.clone().ok_or(SimError::NoItemData)
	}

	/// Makes a new item by full type name (`Base.Axe`) at the clock's world age, outside every container.
	pub fn instance_item(&mut self, full_type: &str) -> Result<ItemId, SimError> {
		let data = self.item_data()?;
		let now = self.state.clock.item_age();
		data.make_item(&mut self.state.items, full_type, now)
			.map_err(SimError::Item)
	}

	/// F3, F4: ages a food item to the clock's world age under the options' rot speed and fridge settings. Does
	/// nothing for an item that is not food.
	pub fn update_food_age(&mut self, item: ItemId) {
		let now = self.state.clock.item_age();
		let settings = self.state.options.aging;
		if self.state.items.item(item).food().is_some() {
			self.state.items.update_food_age(item, now, &settings);
		}
	}

	/// The rule that says whether a container's accept function lets an item in (R7). The default accepts anything;
	/// the Lua boundary installs the shipped functions.
	pub fn item_acceptor(&self) -> &dyn ItemAcceptor {
		self.state.item_acceptor.as_ref()
	}

	/// Replaces the accept-function rule.
	pub fn set_item_acceptor(&mut self, acceptor: Box<dyn ItemAcceptor>) {
		self.state.item_acceptor = acceptor;
	}

	/// The free-standing fluid containers, for reading.
	pub fn fluid_tanks(&self) -> &FluidTanks {
		&self.state.tanks
	}

	/// Makes a free-standing fluid container.
	pub fn new_fluid_tank(&mut self) -> FluidTankId {
		self.state.tanks.add()
	}

	/// The free-standing fluid containers, to change them.
	pub fn fluid_tanks_mut(&mut self) -> &mut FluidTanks {
		&mut self.state.tanks
	}
}

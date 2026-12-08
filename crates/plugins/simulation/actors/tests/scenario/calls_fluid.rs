//! Calls on free-standing fluid containers and the static `Fluid` and `FluidContainer` functions.

use pz_items::FluidTankId;
use pz_items::fluids::{FluidBook, FluidContainer};
use pz_items::inventory::ItemId;

use crate::scenario::run::Run;
use crate::scenario::value::Value;

impl Run<'_> {
	pub fn call_static_fluid(
		&mut self,
		class: &str,
		function: &str,
		args: &[Value],
	) -> Result<Value, String> {
		let data = self.world.item_data().map_err(|e| e.to_string())?;
		let book = &data.fluids;
		match (class, function) {
			("Fluid", "Get") => match &args[0] {
				Value::Text(name) => book
					.find(name)
					.map(Value::Fluid)
					.ok_or_else(|| format!("no fluid {name}")),
				other => Err(format!("Fluid.Get wants a name, got {other:?}")),
			},
			("FluidContainer", "CreateContainer") => Ok(Value::Tank(self.world.new_fluid_tank())),
			("FluidContainer", "CanTransfer") => {
				let (source, target) = (args[0].as_tank()?, args[1].as_tank()?);
				Ok(Value::Bool(
					self.world
						.fluid_tanks_mut()
						.can_transfer(book, source, target),
				))
			}
			("FluidContainer", "Transfer") => {
				let (source, target) = (args[0].as_tank()?, args[1].as_tank()?);
				let amount = args[2].as_f32()?;
				self.world
					.fluid_tanks_mut()
					.transfer(book, source, target, amount);
				Ok(Value::Nil)
			}
			_ => Err(format!("no static function {class}.{function}")),
		}
	}

	pub fn call_on_tank(
		&mut self,
		tank: FluidTankId,
		function: &str,
		args: &[Value],
	) -> Result<Value, String> {
		let data = self.world.item_data().map_err(|e| e.to_string())?;
		let mut tanks = self.world.fluid_tanks_mut();
		call_on_container(tanks.get_mut(tank), &data.fluids, function, args)
	}

	/// Calls on the fluid container an item holds (`item:getFluidContainer()`).
	pub fn call_on_item_fluids(
		&mut self,
		item: ItemId,
		function: &str,
		args: &[Value],
	) -> Result<Value, String> {
		let data = self.world.item_data().map_err(|e| e.to_string())?;
		let mut items = self.world.items_mut();
		let container = items
			.item_mut(item)
			.fluid_container_mut()
			.ok_or_else(|| "the item holds no fluid".to_owned())?;
		call_on_container(container, &data.fluids, function, args)
	}
}

fn call_on_container(
	container: &mut FluidContainer,
	book: &FluidBook,
	function: &str,
	args: &[Value],
) -> Result<Value, String> {
	{
		match function {
			"Empty" => {
				container.empty();
				Ok(Value::Nil)
			}
			"getAmount" => Ok(Value::float(container.amount())),
			"getFreeCapacity" => Ok(Value::float(container.free_capacity())),
			"getCapacity" => Ok(Value::float(container.capacity())),
			"isFull" => Ok(Value::Bool(container.is_full())),
			"isEmpty" => Ok(Value::Bool(container.is_empty())),
			"isMixture" => Ok(Value::Bool(container.is_mixture())),
			"getPrimaryFluid" => Ok(container.primary_fluid().map_or(Value::Nil, |entry| {
				Value::Text(book.info(entry.fluid).name.clone())
			})),
			"getPrimaryFluidAmount" => Ok(Value::float(
				container.primary_fluid().map_or(0.0, |entry| entry.amount),
			)),
			"getColor" => Ok(Value::Colour(container.colour())),
			"setCapacity" => {
				container.set_capacity(args[0].as_f32()?);
				Ok(Value::Nil)
			}
			"addFluid" => {
				container.add_fluid(book, args[0].as_fluid()?, args[1].as_f32()?);
				Ok(Value::Nil)
			}
			"removeFluid" => {
				container.remove_fluid(args[0].as_f32()?);
				Ok(Value::Nil)
			}
			"canAddFluid" => Ok(Value::Bool(
				container.can_add_fluid(book, args[0].as_fluid()?),
			)),
			"contains" => Ok(Value::Bool(container.contains(args[0].as_fluid()?))),
			"getSpecificFluidAmount" => Ok(Value::float(
				container.specific_fluid_amount(args[0].as_fluid()?),
			)),
			"getRatioForFluid" => Ok(Value::float(container.ratio_for_fluid(args[0].as_fluid()?))),
			_ => Err(format!("a fluid container has no method {function}")),
		}
	}
}

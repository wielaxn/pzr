//! Calls on fluid containers and the static `Fluid` and `FluidContainer` functions.

use pz_items::fluids::{FluidContainer, can_transfer, transfer};

use crate::value::Value;
use crate::world::World;

impl World<'_> {
	pub fn call_static_fluid(
		&mut self,
		class: &str,
		function: &str,
		args: &[Value],
	) -> Result<Value, String> {
		match (class, function) {
			("Fluid", "Get") => match &args[0] {
				Value::Text(name) => self
					.env
					.fluids
					.find(name)
					.map(Value::Fluid)
					.ok_or_else(|| format!("no fluid {name}")),
				other => Err(format!("Fluid.Get wants a name, got {other:?}")),
			},
			("FluidContainer", "CreateContainer") => {
				self.tanks.push(FluidContainer::new(*self.store.quirks()));
				Ok(Value::Tank(self.tanks.len() - 1))
			}
			("FluidContainer", "CanTransfer") => {
				let (source, target) = (args[0].as_tank()?, args[1].as_tank()?);
				self.with_two_tanks(source, target, |book, source, target| {
					can_transfer(book, source, target)
				})
				.map(Value::Bool)
			}
			("FluidContainer", "Transfer") => {
				let (source, target) = (args[0].as_tank()?, args[1].as_tank()?);
				let amount = args[2].as_f32()?;
				self.with_two_tanks(source, target, |book, source, target| {
					transfer(book, source, target, amount);
				})
				.map(|()| Value::Nil)
			}
			_ => Err(format!("no static function {class}.{function}")),
		}
	}

	/// Runs `action` with two different fluid containers; the same one twice does nothing (the rule says they differ).
	fn with_two_tanks<T: Default>(
		&mut self,
		source: usize,
		target: usize,
		action: impl FnOnce(&pz_items::fluids::FluidBook, &mut FluidContainer, &mut FluidContainer) -> T,
	) -> Result<T, String> {
		if source == target {
			return Ok(T::default());
		}
		let book = &self.env.fluids;
		let (low, high) = (source.min(target), source.max(target));
		let (head, tail) = self.tanks.split_at_mut(high);
		let (low_tank, high_tank) = (&mut head[low], &mut tail[0]);
		Ok(if source < target {
			action(book, low_tank, high_tank)
		} else {
			action(book, high_tank, low_tank)
		})
	}

	pub fn call_on_tank(
		&mut self,
		tank: usize,
		function: &str,
		args: &[Value],
	) -> Result<Value, String> {
		let book = &self.env.fluids;
		let container = &mut self.tanks[tank];
		match function {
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

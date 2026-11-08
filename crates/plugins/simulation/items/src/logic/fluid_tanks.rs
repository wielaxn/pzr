//! Fluid containers that exist on their own (a bottle or tank made by a script, not held in an inventory) and the
//! transfers between two of them (spec items-containers L1 to L4).

use crate::logic::fluids::{FluidBook, FluidContainer, can_transfer, transfer};
use crate::logic::quirks::Quirks;

/// A fluid container of a world's [`FluidTanks`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FluidTankId(usize);

/// Every free-standing fluid container of a world, in the order they were made.
#[derive(Debug, Default)]
pub struct FluidTanks {
	tanks: Vec<FluidContainer>,
	quirks: Quirks,
}

impl FluidTanks {
	/// No tanks yet; new ones follow the given quirk settings.
	pub fn new(quirks: Quirks) -> FluidTanks {
		FluidTanks {
			tanks: Vec::new(),
			quirks,
		}
	}

	/// Makes an empty tank with no capacity set.
	pub fn add(&mut self) -> FluidTankId {
		self.tanks.push(FluidContainer::new(self.quirks));
		FluidTankId(self.tanks.len() - 1)
	}

	/// The tank. Panics for an id from another world.
	pub fn get(
		&self,
		id: FluidTankId,
	) -> &FluidContainer {
		&self.tanks[id.0]
	}

	/// The tank, to change it.
	pub fn get_mut(
		&mut self,
		id: FluidTankId,
	) -> &mut FluidContainer {
		&mut self.tanks[id.0]
	}

	/// L4: whether a transfer from the source to the target could happen. The same tank twice never can.
	pub fn can_transfer(
		&mut self,
		book: &FluidBook,
		source: FluidTankId,
		target: FluidTankId,
	) -> bool {
		if source == target {
			return false;
		}
		let (from, to) = self.pair_mut(source, target);
		can_transfer(book, from, to)
	}

	/// L4: moves up to `amount` from the source to the target. The same tank twice does nothing.
	pub fn transfer(
		&mut self,
		book: &FluidBook,
		source: FluidTankId,
		target: FluidTankId,
		amount: f32,
	) {
		if source == target {
			return;
		}
		let (from, to) = self.pair_mut(source, target);
		transfer(book, from, to, amount);
	}

	/// Two different tanks at once, in the order asked.
	fn pair_mut(
		&mut self,
		first: FluidTankId,
		second: FluidTankId,
	) -> (&mut FluidContainer, &mut FluidContainer) {
		debug_assert_ne!(first, second);
		let (low, high) = (first.0.min(second.0), first.0.max(second.0));
		let (head, tail) = self.tanks.split_at_mut(high);
		let (low_tank, high_tank) = (&mut head[low], &mut tail[0]);
		if first.0 < second.0 {
			(low_tank, high_tank)
		} else {
			(high_tank, low_tank)
		}
	}
}

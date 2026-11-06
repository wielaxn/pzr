//! L6: moving fluid from one container to another.

use super::book::FluidBook;
use super::container::{FluidContainer, MAX_FLUID_KINDS};

/// L6 `CanTransfer`: the source has something, the target is not full and not input-locked, every fluid of the source
/// may be added to the target, and the kinds of both together do not exceed eight.
pub fn can_transfer(
	book: &FluidBook,
	source: &mut FluidContainer,
	target: &mut FluidContainer,
) -> bool {
	if source.is_empty() || target.is_full() || target.is_input_locked() {
		return false;
	}
	let all_fluids_blend = source
		.entries()
		.iter()
		.all(|entry| target.can_add_fluid(book, entry.fluid));
	if !all_fluids_blend {
		return false;
	}
	let shared = source
		.entries()
		.iter()
		.filter(|entry| target.contains(entry.fluid))
		.count();
	source.entries().len() + target.entries().len() - shared <= MAX_FLUID_KINDS
}

/// L6 `Transfer`: does nothing when [`can_transfer`] is false; otherwise moves the smallest of the amount asked, the
/// source's amount and the target's free room, taking from the source and adding to the target in proportion to the
/// source's shares.
pub fn transfer(
	book: &FluidBook,
	source: &mut FluidContainer,
	target: &mut FluidContainer,
	amount: f32,
) {
	if !can_transfer(book, source, target) {
		return;
	}
	let moved = amount.min(source.amount());
	let moved = moved.min(target.capacity() - target.amount());
	for index in (0..source.entries().len()).rev() {
		let entry = source.entries()[index];
		let part = moved * entry.share;
		target.add_fluid(book, entry.fluid, part);
		source.take_from_entry(index, part);
	}
	source.force_refresh();
	target.force_refresh();
}

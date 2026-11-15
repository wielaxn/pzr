//! One fluid container: up to eight fluids, with an amount each, and the reads that summarise them (L1 to L3, L5,
//! L7 and L8). The summary (total, shares, colour) is recomputed lazily, the first time it is read after a change,
//! and rules L3 and L7 depend on that: removing takes each fluid's share "at the last amount read".

use super::blend::can_blend;
use super::book::{FluidBook, FluidId, PROPERTY_COUNT};
use crate::logic::quirks::Quirks;

/// L4: the most kinds of fluid one container holds.
pub const MAX_FLUID_KINDS: usize = 8;
/// L1: the smallest capacity a fluid container takes.
const MIN_CAPACITY: f32 = 0.05;
/// A new container's capacity before anything sets it (fluids.md C5 default).
const DEFAULT_CAPACITY: f32 = 1.0;
/// L3 and L7: an amount this close to zero is dropped.
const EMPTY_TOLERANCE: f32 = 1.0e-4;
/// L8: `isFull` and `getFreeCapacity` tolerance.
const FULL_TOLERANCE: f32 = 1.0e-4;
/// L8: a total this close to the capacity (or beyond it) reads as the capacity.
const SNAP_TOLERANCE: f32 = 0.001;
/// L5: the colour of a container that never held anything.
const EMPTY_COLOUR: [f32; 3] = [1.0, 1.0, 1.0];

/// One kind of fluid inside a container.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FluidEntry {
	pub fluid: FluidId,
	/// The amount in litres.
	pub amount: f32,
	/// This fluid's share of the total, as of the last summary (L3, L5).
	pub share: f32,
	/// The fluid's colour, kept so the mixture colour needs no fluid book (L5).
	colour: [f32; 3],
}

/// A container of fluids.
#[derive(Debug, Clone, PartialEq)]
pub struct FluidContainer {
	capacity: f32,
	entries: Vec<FluidEntry>,
	/// True when the summary below no longer matches the entries.
	summary_stale: bool,
	/// The total as last summarised, snapped to the capacity when close (L8).
	summarised_amount: f32,
	colour: [f32; 3],
	input_locked: bool,
	quirks: Quirks,
}

impl Default for FluidContainer {
	fn default() -> Self {
		FluidContainer::new(Quirks::default())
	}
}

impl FluidContainer {
	/// An empty container of capacity 1 (`FluidContainer.CreateContainer`).
	pub fn new(quirks: Quirks) -> FluidContainer {
		FluidContainer {
			capacity: DEFAULT_CAPACITY,
			entries: Vec::new(),
			summary_stale: true,
			summarised_amount: 0.0,
			colour: EMPTY_COLOUR,
			input_locked: false,
			quirks,
		}
	}

	/// An empty container for an item's fluid component, with its capacity and input lock.
	pub fn for_item(
		capacity: f32,
		input_locked: bool,
		quirks: Quirks,
	) -> FluidContainer {
		let mut container = FluidContainer::new(quirks);
		container.capacity = capacity.max(MIN_CAPACITY);
		container.input_locked = input_locked;
		container
	}

	/// `getCapacity`.
	pub fn capacity(&self) -> f32 {
		self.capacity
	}

	/// Whether nothing may be poured in (L6).
	pub fn is_input_locked(&self) -> bool {
		self.input_locked
	}

	/// The kinds inside, in the order they were first added.
	pub fn entries(&self) -> &[FluidEntry] {
		&self.entries
	}

	/// L7 `setCapacity`: stored as `max(c, 0.05)`. When the contents then read as more than the capacity, the fluids
	/// are cut. Quirk Q083: with the faithful setting each fluid becomes the new capacity times its amount over the
	/// OLD capacity, and a total not read since its last change reads as at most the new capacity, so is not cut.
	pub fn set_capacity(
		&mut self,
		capacity: f32,
	) {
		let old_capacity = self.capacity;
		self.capacity = capacity.max(MIN_CAPACITY);
		if self.quirks.fluid_shrink_depends_on_last_read {
			if self.amount() > self.capacity {
				self.cut_each_by_old_capacity(old_capacity);
			}
		} else {
			self.cut_to_fit();
		}
		self.summary_stale = true;
	}

	fn cut_each_by_old_capacity(
		&mut self,
		old_capacity: f32,
	) {
		for index in (0..self.entries.len()).rev() {
			let share_of_old = self.entries[index].amount / old_capacity;
			self.entries[index].amount = self.capacity * share_of_old;
			self.drop_if_empty(index);
		}
	}

	/// The plain rule behind quirk Q083: scale every fluid so the total equals the new capacity.
	fn cut_to_fit(&mut self) {
		let total = self.true_total();
		if total <= self.capacity {
			return;
		}
		for index in (0..self.entries.len()).rev() {
			self.entries[index].amount *= self.capacity / total;
			self.drop_if_empty(index);
		}
	}

	fn drop_if_empty(
		&mut self,
		index: usize,
	) {
		if self.entries[index].amount.abs() <= EMPTY_TOLERANCE {
			self.entries.remove(index);
		}
	}

	/// The sum of the amounts, added from the last kind to the first.
	fn true_total(&self) -> f32 {
		self.entries.iter().rev().fold(0.0, |total, entry| total + entry.amount)
	}

	/// The total a read shows without refreshing anything: the stored summary when it is current.
	pub fn peek_amount(&self) -> f32 {
		if self.summary_stale {
			self.snapped(self.true_total())
		} else {
			self.summarised_amount
		}
	}

	/// L8, quirk Q086: a total within 0.001 below the capacity, or above it, reads as the capacity.
	fn snapped(
		&self,
		total: f32,
	) -> f32 {
		let snaps = self.quirks.fluid_amount_snaps_to_capacity;
		if snaps && self.capacity - total < SNAP_TOLERANCE {
			self.capacity
		} else {
			total
		}
	}

	/// Recomputes total, shares and colour when something changed since they were last read.
	fn refresh_summary(&mut self) {
		if self.summary_stale {
			self.recompute_summary();
		}
	}

	/// Total, each fluid's share and the share-weighted colour.
	fn recompute_summary(&mut self) {
		let total = self.true_total();
		if total > 0.0 {
			let mut colour = [0.0_f32; 3];
			for entry in &mut self.entries {
				entry.share = entry.amount / total;
				for (channel, value) in colour.iter_mut().zip(entry.colour) {
					*channel += value * entry.share;
				}
			}
			self.colour = colour;
		}
		self.summarised_amount = self.snapped(total);
		self.summary_stale = false;
	}

	/// `getAmount`: the total, which reads as the capacity when within 0.001 below it or above it (L8, quirk Q086).
	pub fn amount(&mut self) -> f32 {
		self.refresh_summary();
		self.summarised_amount
	}

	/// `isEmpty`.
	pub fn is_empty(&mut self) -> bool {
		self.amount() == 0.0
	}

	/// `isFull`: the amount is within 1e-4 of the capacity (L8).
	pub fn is_full(&mut self) -> bool {
		(self.amount() - self.capacity).abs() <= FULL_TOLERANCE
	}

	/// `getFreeCapacity`: capacity minus amount, or 0 when that is within 1e-4 of 0 (L8).
	pub fn free_capacity(&mut self) -> f32 {
		let free = self.capacity - self.amount();
		if free.abs() <= FULL_TOLERANCE {
			0.0
		} else {
			free
		}
	}

	/// `contains`.
	pub fn contains(
		&self,
		fluid: FluidId,
	) -> bool {
		self.entries.iter().any(|entry| entry.fluid == fluid)
	}

	/// L4 `canAddFluid`: not when eight other kinds are inside, and only when every fluid inside blends both ways.
	pub fn can_add_fluid(
		&self,
		book: &FluidBook,
		fluid: FluidId,
	) -> bool {
		if self.entries.len() >= MAX_FLUID_KINDS && !self.contains(fluid) {
			return false;
		}
		self.entries.iter().all(|entry| can_blend(book, entry.fluid, fluid, &self.quirks))
	}

	/// L2 `addFluid`: nothing for an amount of 0 or less, a full container or a fluid that does not blend; otherwise
	/// at most the room left. A second addition of the same fluid joins its entry.
	pub fn add_fluid(
		&mut self,
		book: &FluidBook,
		fluid: FluidId,
		amount: f32,
	) {
		let wanted = amount.max(0.0);
		if wanted <= 0.0 || self.is_full() || !self.can_add_fluid(book, fluid) {
			return;
		}
		let room = self.capacity - self.amount();
		let added = wanted.min(room);
		match self.entries.iter_mut().find(|entry| entry.fluid == fluid) {
			Some(entry) => entry.amount += added,
			None => self.entries.push(FluidEntry {
				fluid,
				amount: added,
				share: 0.0,
				colour: book.info(fluid).colour,
			}),
		}
		self.summary_stale = true;
	}

	/// `Empty`: takes every fluid out.
	pub fn empty(&mut self) {
		self.entries.clear();
		self.summary_stale = true;
	}

	/// Gives the fluid inside a colour of its own (a dye the script lists with its colour); nothing when the fluid is not inside.
	pub fn set_fluid_colour(
		&mut self,
		fluid: FluidId,
		colour: [f32; 3],
	) {
		if let Some(entry) = self.entries.iter_mut().find(|entry| entry.fluid == fluid) {
			entry.colour = colour;
			self.summary_stale = true;
		}
	}

	/// L3 `removeFluid`: nothing for 0 or less or an empty container; otherwise the amount, limited to what is
	/// there, comes from every fluid in proportion to its share as of the last read.
	pub fn remove_fluid(
		&mut self,
		amount: f32,
	) {
		let wanted = amount.max(0.0);
		if wanted <= 0.0 || self.is_empty() {
			return;
		}
		let removed = wanted.min(self.amount());
		for index in (0..self.entries.len()).rev() {
			let part = removed * self.entries[index].share;
			self.entries[index].amount -= part;
			self.drop_if_empty(index);
		}
		self.summary_stale = true;
	}

	/// `getSpecificFluidAmount`: 0 for an empty container or a fluid not inside.
	pub fn specific_fluid_amount(
		&mut self,
		fluid: FluidId,
	) -> f32 {
		if self.is_empty() {
			return 0.0;
		}
		self.entries.iter().find(|entry| entry.fluid == fluid).map_or(0.0, |entry| entry.amount)
	}

	/// L5 `getPrimaryFluid`: the kind with the largest amount (the first on a tie); none when empty.
	pub fn primary_fluid(&mut self) -> Option<FluidEntry> {
		if self.is_empty() {
			return None;
		}
		let mut best = *self.entries.first()?;
		for entry in &self.entries {
			if entry.amount > best.amount {
				best = *entry;
			}
		}
		Some(best)
	}

	/// L5 `isMixture`: more than one kind inside.
	pub fn is_mixture(&self) -> bool {
		self.entries.len() > 1
	}

	/// L5 `getRatioForFluid`: the kind's share as of the last read; 0 for a fluid not inside.
	pub fn ratio_for_fluid(
		&self,
		fluid: FluidId,
	) -> f32 {
		self.entries.iter().find(|entry| entry.fluid == fluid).map_or(0.0, |entry| entry.share)
	}

	/// The per-litre values of the content as one mixture: per property the sum over the kinds of share times the kind's own value, in the data's
	/// units (fluids-water F2: water 0.5 and bleach 0.5 give the sum of the two halves). An empty container has none.
	pub fn mixture_properties(
		&mut self,
		book: &FluidBook,
	) -> [f32; PROPERTY_COUNT] {
		self.refresh_summary();
		let mut mixture = [0.0_f32; PROPERTY_COUNT];
		for entry in &self.entries {
			for (sum, own) in mixture.iter_mut().zip(book.info(entry.fluid).properties) {
				*sum += entry.share * own;
			}
		}
		mixture
	}

	/// L5 `getColor`: per channel the sum over kinds of share times colour.
	pub fn colour(&mut self) -> [f32; 3] {
		self.refresh_summary();
		self.colour
	}

	/// L6: removes `part` of the entry at `index` and drops it when it is left empty.
	pub(super) fn take_from_entry(
		&mut self,
		index: usize,
		part: f32,
	) {
		self.entries[index].amount -= part;
		self.drop_if_empty(index);
	}

	/// L6: recomputes the summary whatever its state.
	pub(super) fn force_refresh(&mut self) {
		self.recompute_summary();
	}
}

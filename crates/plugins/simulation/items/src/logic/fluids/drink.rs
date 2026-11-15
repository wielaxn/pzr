//! Drinking from a fluid container (spec: sim/fluids-water.md F1 to F5): how much a drink takes and what it gives the drinker.

use super::book::{FluidBook, PROPERTY_COUNT};
use super::container::FluidContainer;

/// F5: poison per level of a fluid's poison effect.
const POISON_PER_LEVEL: f32 = 7.0;
/// F5: the whole poison of a drink is scaled by this when the container holds tainted water.
const TAINTED_WATER_POISON_FACTOR: f32 = 0.75;
/// The names of the fluids the poison rules single out.
const TAINTED_WATER: &str = "TaintedWater";
const BLEACH: &str = "Bleach";

/// What one drink took and gives, before the drinker's traits (F2, F5).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drink {
	/// The litres drunk.
	pub litres: f32,
	/// The container's content as one mixture: the per-litre values of every drinking property, in the data's units (F2).
	pub per_litre: [f32; PROPERTY_COUNT],
	/// The poison of the drink: per fluid with drinking values 7 per level of its poison effect times its litres, scaled by 0.75 with tainted water inside.
	pub poison: f32,
	/// The container held tainted water.
	pub had_tainted_water: bool,
	/// The fluid with the largest amount is bleach.
	pub mostly_bleach: bool,
}

impl FluidContainer {
	/// A drink of `share` of the content (F1): 1 or more takes everything, 0 or less takes nothing. The litres come from every fluid in
	/// proportion to its amount. `None` when nothing was drunk.
	pub fn drink(
		&mut self,
		share: f32,
		book: &FluidBook,
	) -> Option<Drink> {
		if share <= 0.0 || self.is_empty() {
			return None;
		}
		let litres = if share >= 1.0 {
			self.amount()
		} else {
			share * self.amount()
		};
		let per_litre = self.mixture_properties(book);
		let drink = Drink {
			litres,
			per_litre,
			poison: self.poison_of(litres, book),
			had_tainted_water: self.holds_named(TAINTED_WATER, book),
			mostly_bleach: self.primary_is_named(BLEACH, book),
		};
		self.remove_fluid(litres);
		Some(drink)
	}

	/// F5: the poison of `litres` drunk from this content.
	fn poison_of(
		&self,
		litres: f32,
		book: &FluidBook,
	) -> f32 {
		let sum: f32 = self
			.entries()
			.iter()
			.map(|entry| (entry, book.info(entry.fluid)))
			.filter(|(_, info)| info.has_properties)
			.map(|(entry, info)| info.poison_level as f32 * POISON_PER_LEVEL * entry.share * litres)
			.sum();
		if self.holds_named(TAINTED_WATER, book) {
			sum * TAINTED_WATER_POISON_FACTOR
		} else {
			sum
		}
	}

	fn holds_named(
		&self,
		name: &str,
		book: &FluidBook,
	) -> bool {
		self.entries().iter().any(|entry| book.info(entry.fluid).name == name)
	}

	fn primary_is_named(
		&mut self,
		name: &str,
		book: &FluidBook,
	) -> bool {
		self.primary_fluid().is_some_and(|entry| book.info(entry.fluid).name == name)
	}
}

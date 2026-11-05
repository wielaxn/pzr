//! A record: what the erosion rules decided to grow on a square (spec `spec/data/erosion.md`, Outputs), and how the
//! erosion clock shows it (R50).

use crate::category::Category;

/// One growth on a square.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Record {
	pub category: Category,
	/// Kind number, 0-based, as in `spec/data/erosion-kinds.tsv`; for grass the picture column 0 to 5.
	pub kind: u8,
	/// The clock value at which the growth first shows; 0 for objects that exist from the start.
	pub first_appearance: i32,
	/// The highest growth step; 0 for a plant.
	pub last_step: u8,
	/// The growth step shown so far.
	pub step_reached: u8,
}

/// R50: a tree or bush grows one step per `GROWTH_CYCLE_CLOCK_UNITS / (last step + 1)` clock units.
const GROWTH_CYCLE_CLOCK_UNITS: i32 = 60;
/// R50: grass grows through three steps (young, half grown, grown) in one cycle.
const GRASS_STEPS: i32 = 3;
const GRASS_LAST_STEP: u8 = 2;

impl Record {
	/// R50: whether the clock has reached the record's first appearance.
	pub fn shows_at(&self, clock: i32) -> bool {
		self.first_appearance <= clock
	}

	/// R50: the step the record shows at this clock (the clock has reached the first appearance).
	pub fn step_at(&self, clock: i32) -> u8 {
		match self.category {
			Category::Tree | Category::Bush => self.tree_or_bush_step(clock),
			Category::Grass => self.grass_step(clock),
			Category::Plant => 0,
		}
	}

	/// `floor((clock - first) / (60 / (last + 1)))`, never lower than the step reached, never above the last step.
	fn tree_or_bush_step(&self, clock: i32) -> u8 {
		let steps = i32::from(self.last_step) + 1;
		let grown = ((clock - self.first_appearance) * steps).div_euclid(GROWTH_CYCLE_CLOCK_UNITS);
		let grown = u8::try_from(grown.max(0)).unwrap_or(u8::MAX);
		grown.max(self.step_reached).min(self.last_step)
	}

	/// Grass is done once it has reached its last step; a lower step is recomputed from the clock.
	fn grass_step(&self, clock: i32) -> u8 {
		if self.step_reached >= GRASS_LAST_STEP {
			return GRASS_LAST_STEP;
		}
		let grown = (clock * GRASS_STEPS).div_euclid(GROWTH_CYCLE_CLOCK_UNITS);
		u8::try_from(grown.max(0)).map_or(GRASS_LAST_STEP, |step| step.min(GRASS_LAST_STEP))
	}
}

#[cfg(test)]
mod tests;

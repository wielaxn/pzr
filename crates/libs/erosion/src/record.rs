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
pub const GRASS_LAST_STEP: u8 = 2;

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
mod tests {
	use super::*;

	fn record(
		category: Category,
		first_appearance: i32,
		last_step: u8,
		step_reached: u8,
	) -> Record {
		Record {
			category,
			kind: 0,
			first_appearance,
			last_step,
			step_reached,
		}
	}

	#[test]
	fn a_record_shows_from_its_first_appearance() {
		let tree = record(Category::Tree, 66, 1, 0);
		assert!(!tree.shows_at(65));
		assert!(tree.shows_at(66));
		assert!(tree.shows_at(500));
	}

	#[test]
	fn a_tree_with_last_step_3_grows_one_step_per_15_clock_units() {
		let tree = record(Category::Tree, 10, 3, 0);
		let steps: Vec<u8> = [10, 24, 25, 39, 40, 54, 55, 70]
			.map(|clock| tree.step_at(clock))
			.into();
		assert_eq!(steps, [0, 0, 1, 1, 2, 2, 3, 3]);
	}

	#[test]
	fn a_bush_with_last_step_1_grows_one_step_per_30_clock_units() {
		let bush = record(Category::Bush, 40, 1, 0);
		assert_eq!(bush.step_at(69), 0);
		assert_eq!(bush.step_at(70), 1);
		assert_eq!(bush.step_at(1_000), 1);
	}

	#[test]
	fn growth_is_over_at_clock_106_for_the_slowest_tree() {
		// Noise value 54: first appearance 76, last step 1, step 1 at 76 + 30.
		let tree = record(Category::Tree, 76, 1, 0);
		assert_eq!(tree.step_at(105), 0);
		assert_eq!(tree.step_at(106), 1);
	}

	#[test]
	fn the_steps_of_the_biggest_trees_split_the_cycle_evenly() {
		let extra_large = record(Category::Tree, 0, 7, 0);
		// Eight steps in 60 units: one per 7.5.
		assert_eq!(extra_large.step_at(14), 1);
		assert_eq!(extra_large.step_at(15), 2);
		assert_eq!(extra_large.step_at(59), 7);
		assert_eq!(extra_large.step_at(60), 7);
	}

	#[test]
	fn a_tree_never_goes_back_below_the_step_it_reached() {
		let tree = record(Category::Tree, 0, 3, 3);
		assert_eq!(tree.step_at(0), 3);
		let stand_in_before_its_time = record(Category::Tree, 50, 3, 2);
		assert_eq!(
			stand_in_before_its_time.step_at(10),
			2,
			"a clock below the first appearance does not lower it"
		);
	}

	#[test]
	fn grass_that_is_not_fully_grown_is_recomputed_from_the_clock() {
		let half_grown = record(Category::Grass, 0, 2, 1);
		assert_eq!(half_grown.step_at(0), 0);
		assert_eq!(half_grown.step_at(19), 0);
		assert_eq!(half_grown.step_at(20), 1);
		assert_eq!(half_grown.step_at(39), 1);
		assert_eq!(half_grown.step_at(40), 2);
		assert_eq!(half_grown.step_at(500), 2);
	}

	#[test]
	fn grass_that_is_fully_grown_stays_so() {
		let grown = record(Category::Grass, 0, 2, 2);
		assert_eq!(grown.step_at(0), 2);
	}

	#[test]
	fn a_plant_has_no_steps() {
		assert_eq!(record(Category::Plant, 60, 0, 0).step_at(100), 0);
	}

	#[test]
	fn a_negative_or_huge_clock_does_not_break_the_steps() {
		let tree = record(Category::Tree, 10, 3, 0);
		assert_eq!(tree.step_at(-100), 0);
		assert_eq!(tree.step_at(i32::MAX / 8), 3);
		assert_eq!(record(Category::Grass, 0, 2, 0).step_at(-5), 0);
	}
}

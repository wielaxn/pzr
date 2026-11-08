//! Container capacity rules C1 to C4 (spec: sim/items-containers.md, ledger sim.items.capacity.001): the stored
//! capacity limits, the cap a bag's own weight puts on it, the trait multipliers and the weight reduction range.

/// C1: the highest capacity a free container (not part of an item) reads back.
pub const FREE_CONTAINER_CAPACITY_LIMIT: i32 = 100;
/// C1: the highest capacity the container of an item (a bag) reads back.
pub const ITEM_CONTAINER_CAPACITY_LIMIT: i32 = 50;
/// C1: the capacity of a character's own inventory.
pub const CHARACTER_INVENTORY_CAPACITY: i32 = 50;
/// C2: a bag item reads at most this minus its own weight (whole part) as its capacity.
const BAG_CAPACITY_CEILING: f32 = 50.0;
/// C3: `Organized` multiplies the capacity by this, and gives at least this many more units.
const ORGANIZED_FACTOR: f32 = 1.3;
const ORGANIZED_MINIMUM_GAIN: i32 = 1;
/// C3: `Disorganized` multiplies the capacity by this, and never goes below one unit.
const DISORGANIZED_FACTOR: f32 = 0.7;
const DISORGANIZED_MINIMUM_CAPACITY: f32 = 1.0;
/// C4: weight reduction is a percentage.
const MIN_WEIGHT_REDUCTION: i32 = 0;
const MAX_WEIGHT_REDUCTION: i32 = 100;

/// Where a container sits, which decides its capacity limit (C1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Placement {
	/// A container on its own (a crate, a fridge, a script-made box).
	Free,
	/// The container of a bag or other item.
	InsideItem,
}

/// A carrier trait that changes container capacity (C3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapacityTrait {
	Organized,
	Disorganized,
}

/// C1: the capacity a container reads back. Only the upper limit applies; zero and negative values read as set.
pub fn stored_capacity(
	set_capacity: i32,
	placement: Placement,
) -> i32 {
	let limit = match placement {
		Placement::Free => FREE_CONTAINER_CAPACITY_LIMIT,
		Placement::InsideItem => ITEM_CONTAINER_CAPACITY_LIMIT,
	};
	set_capacity.min(limit)
}

/// C2: the capacity a bag item reads: the container's capacity, limited to the whole part of 50 minus the bag's weight.
pub fn bag_item_capacity(
	container_capacity: i32,
	bag_weight: f32,
) -> i32 {
	let ceiling = BAG_CAPACITY_CEILING - bag_weight;
	if container_capacity as f32 > ceiling {
		ceiling as i32
	} else {
		container_capacity
	}
}

/// C3: the capacity a carrier with this trait gets from a container that is not their own inventory.
pub fn capacity_for_trait(
	capacity: i32,
	carrier_trait: Option<CapacityTrait>,
) -> i32 {
	match carrier_trait {
		Some(CapacityTrait::Organized) => {
			let scaled = capacity as f32 * ORGANIZED_FACTOR;
			scaled.max((capacity + ORGANIZED_MINIMUM_GAIN) as f32) as i32
		}
		Some(CapacityTrait::Disorganized) => {
			let scaled = capacity as f32 * DISORGANIZED_FACTOR;
			scaled.max(DISORGANIZED_MINIMUM_CAPACITY) as i32
		}
		None => capacity,
	}
}

/// C4: a weight reduction is a whole percentage from 0 to 100.
pub fn clamp_weight_reduction(percent: i32) -> i32 {
	percent.clamp(MIN_WEIGHT_REDUCTION, MAX_WEIGHT_REDUCTION)
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn free_containers_read_at_most_100_and_negative_values_as_set() {
		assert_eq!(stored_capacity(150, Placement::Free), 100);
		assert_eq!(stored_capacity(-5, Placement::Free), -5);
		assert_eq!(stored_capacity(101, Placement::InsideItem), 50);
	}

	#[test]
	fn a_heavy_bag_reads_a_negative_capacity() {
		assert_eq!(bag_item_capacity(15, 1.0), 15);
		assert_eq!(bag_item_capacity(50, 1.0), 49);
		assert_eq!(bag_item_capacity(15, 60.0), -10);
	}

	#[test]
	fn trait_examples_from_the_spec() {
		use CapacityTrait::*;
		assert_eq!(capacity_for_trait(15, Some(Organized)), 19);
		assert_eq!(capacity_for_trait(10, Some(Disorganized)), 7);
		assert_eq!(capacity_for_trait(100, Some(Organized)), 130);
		assert_eq!(capacity_for_trait(10, None), 10);
	}

	#[test]
	fn weight_reduction_is_limited_to_0_to_100() {
		assert_eq!(clamp_weight_reduction(-10), 0);
		assert_eq!(clamp_weight_reduction(150), 100);
	}
}

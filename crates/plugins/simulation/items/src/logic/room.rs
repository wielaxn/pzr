//! Room rules R0 to R2 and R5 (spec: sim/items-containers.md, ledger sim.items.room.001): the rounding before a room
//! test, whether an item or weight fits, free capacity and the maximum item size. The rules about who carries a bag
//! (R4) and accept functions (R7) need the inventory and are in [`crate::logic::inventory`].

/// R0: weights are rounded to hundredths before a room test.
const HUNDREDTHS_PER_UNIT: f32 = 100.0;
/// R0: a fraction of at least this rounds up.
const ROUND_UP_FRACTION: f32 = 0.5;

/// R0: rounds a positive weight half up to hundredths (multiply by 100, drop the fraction, add one first when the
/// fraction was at least one half, divide by 100).
pub fn round_to_hundredths(weight: f32) -> f32 {
	let scaled = weight * HUNDREDTHS_PER_UNIT;
	let whole = scaled as i32;
	let fraction = scaled - whole as f32;
	let rounded = if fraction >= ROUND_UP_FRACTION {
		scaled + 1.0
	} else {
		scaled
	};
	(rounded as i32) as f32 / HUNDREDTHS_PER_UNIT
}

/// R1: whether `candidate_weight` fits next to what the container's carried or contents weight already holds. The
/// held weight is rounded first, the sum is not.
pub fn fits(
	held_weight: f32,
	candidate_weight: f32,
	effective_capacity: i32,
) -> bool {
	round_to_hundredths(held_weight) + candidate_weight <= effective_capacity as f32
}

/// R2: the capacity left, never below zero.
pub fn free_capacity(
	effective_capacity: i32,
	held_weight: f32,
) -> f32 {
	(effective_capacity as f32 - round_to_hundredths(held_weight)).max(0.0)
}

/// R2: a container is full when no capacity is left.
pub fn is_full(
	effective_capacity: i32,
	held_weight: f32,
) -> bool {
	free_capacity(effective_capacity, held_weight) <= 0.0
}

/// R5: a bag with a maximum item size refuses heavier candidates (equal fits). A size of 0 or less means no limit.
pub fn exceeds_max_item_size(
	max_item_size: f32,
	candidate_weight: f32,
) -> bool {
	max_item_size > 0.0 && candidate_weight > max_item_size
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn rounding_is_half_up_to_hundredths() {
		assert_eq!(round_to_hundredths(9.995), 10.0);
		assert_eq!(round_to_hundredths(9.994), 9.99);
		assert_eq!(round_to_hundredths(0.0), 0.0);
	}

	#[test]
	fn a_container_holding_9_995_refuses_0_005_in_capacity_10() {
		// spec R1: rounded 10.00 + 0.005 > 10, where the unrounded sum would fit
		assert!(!fits(9.995, 0.005, 10));
		assert!(fits(9.99, 0.01, 10));
	}

	#[test]
	fn ten_items_of_a_tenth_fill_capacity_one() {
		let held = (0..10).fold(0.0_f32, |sum, _| sum + 0.1);
		assert!(!fits(held, 0.1, 1));
		assert!(is_full(1, held));
	}

	#[test]
	fn max_item_size_two_accepts_2_and_refuses_2_01() {
		assert!(!exceeds_max_item_size(2.0, 2.0));
		assert!(exceeds_max_item_size(2.0, 2.01));
		assert!(!exceeds_max_item_size(0.0, 99.0));
	}
}

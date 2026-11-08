//! The shoe-and-bag factor of the speed rules (spec movement-combat V3, V4).

use pz_items::inventory::{ContainerId, ItemId, ItemStore};

use super::constants::{BAG_LOAD_DIVISOR, SHOD_FACTOR, UNSHOD_FACTOR};

/// The body location of shoes in stored form.
pub const SHOES_LOCATION: &str = "base:shoes";

/// What the character's shoes and worn bags do to the speed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GearFactors {
	/// V3: 0.85 with no shoes or ruined ones, else 1. This is what `getRunSpeedModifier` reads.
	pub shoe: f32,
	/// V4: the shoe factor plus the effect of each worn bag; the factor the base and run speeds use.
	pub full: f32,
}

impl Default for GearFactors {
	/// A character with nothing worn.
	fn default() -> Self {
		GearFactors {
			shoe: UNSHOD_FACTOR,
			full: UNSHOD_FACTOR,
		}
	}
}

/// V3: the shoe factor of the item worn on the shoes location.
fn shoe_factor(
	store: &ItemStore,
	inventory: ContainerId,
) -> f32 {
	match store.worn_at(inventory, SHOES_LOCATION) {
		Some(shoes) if !store.item(shoes).condition().is_broken() => SHOD_FACTOR,
		_ => UNSHOD_FACTOR,
	}
}

/// V4: what one worn bag adds to the factor: `(r - 1) * (1 + c / (2 k))` for the bag's run modifier `r`, the weight
/// inside `c` and its capacity `k`. A bag with no capacity has no load term (the division is not defined).
fn bag_term(
	store: &ItemStore,
	bag: ItemId,
) -> Option<f32> {
	let inner = store.item(bag).inner_container()?;
	let modifier = store.item(bag).run_speed_modifier();
	let capacity = store.container_capacity(inner) as f32;
	let load_share = if capacity > 0.0 {
		store.container_contents_weight(inner) / (BAG_LOAD_DIVISOR * capacity)
	} else {
		0.0
	};
	Some((modifier - 1.0) * (1.0 + load_share))
}

/// V3, V4: the factors of the character whose inventory this is, from what is worn now.
pub fn gear_factors(
	store: &ItemStore,
	inventory: ContainerId,
) -> GearFactors {
	let shoe = shoe_factor(store, inventory);
	let bags: f32 =
		store.worn_items(inventory).into_iter().filter_map(|worn| bag_term(store, worn)).sum();
	GearFactors {
		shoe,
		full: shoe + bags,
	}
}

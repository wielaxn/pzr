//! The chance of one list entry (spec: sim/loot-decay.md L5, L12): `v = (c x 100 x kind multiplier + density term) x age factor` in 32-bit floats in
//! that order, spawned when a whole number drawn from 0 to 9,999 is below `v`.

use super::items::LootItem;
use super::options::LootOptions;
use pz_core::WorldRng;

/// The draw is a whole number below this.
const DRAW_BOUND: u32 = 10_000;
/// L5: a junk entry's number is multiplied by this.
const JUNK_FACTOR: f32 = 1.4;
/// L5: the factor of an item that doubles in a world with no zombies.
const NO_ZOMBIES_FACTOR: f32 = 2.0;
/// L5: a table number is a percentage of a hundredth.
const PERCENT_SCALE: f32 = 100.0;
/// L12: the density the term counts at most.
const DENSITY_CAP: f32 = 8.0;

/// How an entry's number is read: whether its list is a junk list, and the world's density and age terms.
#[derive(Debug, Clone, Copy)]
pub struct ChanceTerms {
	pub junk: bool,
	/// L12: the zombie loot density of the chunk.
	pub density: f32,
	/// L13: the factor the age of the world gives.
	pub age_factor: f32,
}

/// L5: how many of the 10,000 draws spawn the entry; the entry's chance is this over 10,000. A positive `v` below 1 rounds up to one draw (quirk
/// Q121).
pub fn spawn_draws(
	table_number: f32,
	item: &LootItem,
	list_ignores_density: bool,
	options: &LootOptions,
	terms: ChanceTerms,
) -> u32 {
	let mut factor = 1.0_f32;
	if terms.junk {
		factor *= JUNK_FACTOR;
	}
	if item.more_when_no_zombies && options.no_zombies {
		factor *= NO_ZOMBIES_FACTOR;
	}
	let multiplier = if terms.junk && item.multiplier > 0.0 {
		1.0
	} else {
		item.multiplier
	};
	if multiplier == 0.0 {
		return 0;
	}
	let density = density_term(item, list_ignores_density, options, terms);
	let scaled = (table_number * factor) * PERCENT_SCALE;
	let value = ((scaled * multiplier) + density) * terms.age_factor;
	if value <= 0.0 {
		return 0;
	}
	value.ceil().min(DRAW_BOUND as f32) as u32
}

/// L12: `e x min(d, 8)` for an entry that does not ignore the density, none for a junk entry.
fn density_term(
	item: &LootItem,
	list_ignores_density: bool,
	options: &LootOptions,
	terms: ChanceTerms,
) -> f32 {
	if terms.junk || item.ignores_density || list_ignores_density {
		return 0.0;
	}
	options.zombie_loot_effect * terms.density.min(DENSITY_CAP)
}

/// Draws once for the entry.
pub fn spawns(
	draws: u32,
	rng: &mut WorldRng,
) -> bool {
	draws > 0 && rng.below(u64::from(DRAW_BOUND)) < u64::from(draws)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn item(multiplier: f32) -> LootItem {
		LootItem {
			create_text: "Base.X".to_owned(),
			type_name: "X".to_owned(),
			weight: 1.0,
			multiplier,
			more_when_no_zombies: false,
			ignores_density: false,
			companion: None,
			gun: None,
		}
	}

	fn plain(junk: bool) -> ChanceTerms {
		ChanceTerms {
			junk,
			density: 0.0,
			age_factor: 1.0,
		}
	}

	#[test]
	fn a_fraction_of_a_draw_rounds_up_to_one_in_ten_thousand() {
		let options = LootOptions::default();
		assert_eq!(spawn_draws(0.1, &item(0.6), false, &options, plain(false)), 6);
		assert_eq!(spawn_draws(0.01, &item(0.6), false, &options, plain(false)), 1);
		assert_eq!(spawn_draws(0.21, &item(0.6), false, &options, plain(false)), 13);
		assert_eq!(spawn_draws(0.0, &item(0.6), false, &options, plain(false)), 0);
	}

	#[test]
	fn a_certain_entry_is_capped_at_every_draw() {
		let options = LootOptions::default();
		assert_eq!(spawn_draws(100_000.0, &item(0.6), false, &options, plain(false)), 10_000);
	}

	#[test]
	fn a_junk_entry_uses_one_and_four_tenths_and_ignores_the_kind() {
		let options = LootOptions::default();
		assert_eq!(spawn_draws(10.0, &item(0.6), false, &options, plain(true)), 1400);
		assert_eq!(spawn_draws(10.0, &item(0.0), false, &options, plain(true)), 0);
	}

	#[test]
	fn items_that_double_without_zombies_double_only_then() {
		let mut more = item(0.6);
		more.more_when_no_zombies = true;
		let with_zombies = LootOptions::default();
		let none = LootOptions {
			no_zombies: true,
			..LootOptions::default()
		};
		assert_eq!(spawn_draws(10.0, &more, false, &with_zombies, plain(false)), 600);
		assert_eq!(spawn_draws(10.0, &more, false, &none, plain(false)), 1200);
	}

	#[test]
	fn the_density_term_counts_up_to_eight_and_not_for_ignoring_items() {
		let options = LootOptions {
			zombie_loot_effect: 10.0,
			..LootOptions::default()
		};
		let dense = ChanceTerms {
			density: 20.0,
			..plain(false)
		};
		assert_eq!(spawn_draws(0.0, &item(0.6), false, &options, dense), 80);
		assert_eq!(spawn_draws(0.0, &item(0.6), true, &options, dense), 0);
		let mut ignoring = item(0.6);
		ignoring.ignores_density = true;
		assert_eq!(spawn_draws(0.0, &ignoring, false, &options, dense), 0);
	}

	#[test]
	fn the_age_factor_scales_the_whole_value() {
		let options = LootOptions::default();
		let old = ChanceTerms {
			age_factor: 0.5,
			..plain(false)
		};
		assert_eq!(spawn_draws(10.0, &item(1.0), false, &options, old), 500);
	}
}

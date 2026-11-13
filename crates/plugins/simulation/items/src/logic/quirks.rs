//! The original's odd behaviours in items and containers that this crate keeps by default, one switch each
//! (docs/parity/fixes.md rows Q083 to Q087; docs/design/engine-settings.md). Every field is `true` for the faithful
//! behaviour, so `Quirks::default()` reproduces the original. A `false` field turns on the plain rule named in its
//! comment. Q332 is declared to the settings registry ([`crate::logic::switches`]) and read by [`Quirks::from_settings`]; the others wait for
//! their declarations, and the caller passes their values. Q334 to Q337 (the creation functions) are declared and read the same way.

use pz_settings::ResolvedSettings;

use super::switches::{
	CLIPPING_TRANSLATED_NAME, FABRIC_LIPSTICK_COLOURS, MAGAZINE_DATE_RANGE,
	RANDOM_COLOUR_SKIPS_LAST, REMOVE_BY_TEXT,
};

/// One switch per kept quirk. `true` keeps the original's behaviour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quirks {
	/// Q083: shrinking a fluid container below its contents cuts the fluids only when the amount was read since the
	/// last change, and then to the new capacity times the share of the OLD capacity. `false`: whenever the contents
	/// exceed the new capacity, every fluid is scaled so the total equals the new capacity.
	pub fluid_shrink_depends_on_last_read: bool,
	/// Q084: using a depleted keep-on-deplete drainable keeps counting uses below zero. `false`: the uses stay at 0.
	pub drainable_counts_below_zero: bool,
	/// Q085: a blend list with no entries allows every fluid, whitelist or not. `false`: an empty whitelist allows
	/// nothing but the fluid itself; an empty blacklist still allows everything.
	pub empty_blend_list_allows_everything: bool,
	/// Q086: a fluid container reports its capacity as the amount when the stored total is within 0.001 below it.
	/// `false`: the reads show the true total.
	pub fluid_amount_snaps_to_capacity: bool,
	/// Q087: cooked food keeps the cooked hunger value (x1.3) even when it is also burnt, stale or rotten.
	/// `false`: burnt, stale and rotten cut the value first and only plain cooked food gains the 30 percent.
	pub cooked_food_ignores_spoilage: bool,
	/// Q332: removing an item by type text takes a use from an item with several uses and leaves it listed with no container link.
	/// `false`: the item keeps its link, as with `RemoveOneOf`.
	pub remove_by_text_unlinks_item: bool,
	/// Q334: the random colour function never draws the last of the 142 named colours. `false`: it draws from all of them.
	pub random_colour_skips_last: bool,
	/// Q335: fabric rolls and yarn are coloured from the lipstick table. `false`: from the fabric roll table.
	pub fabric_colour_uses_lipstick_table: bool,
	/// Q336: a recipe clipping stores the recipe's translated name in its learned list. `false`: the recipe id, as the schematics do.
	pub clipping_learns_translated_name: bool,
	/// Q337: a magazine's date ignores its own first year, and only the year 1993 is limited to January to July. `false`: the date starts at the
	/// magazine's first year and the start year's months are limited.
	pub magazine_date_ignores_first_year: bool,
}

impl Default for Quirks {
	fn default() -> Self {
		Quirks {
			fluid_shrink_depends_on_last_read: true,
			drainable_counts_below_zero: true,
			empty_blend_list_allows_everything: true,
			fluid_amount_snaps_to_capacity: true,
			cooked_food_ignores_spoilage: true,
			remove_by_text_unlinks_item: true,
			random_colour_skips_last: true,
			fabric_colour_uses_lipstick_table: true,
			clipping_learns_translated_name: true,
			magazine_date_ignores_first_year: true,
		}
	}
}

impl Quirks {
	/// The quirks the settings decided. A switch the settings do not know keeps the original's behaviour.
	pub fn from_settings(settings: &ResolvedSettings) -> Quirks {
		let stock = Quirks::default();
		Quirks {
			// pzr:quirk Q332 faithful.items.remove-by-text removal by type text leaves a used item listed with no container link; the clean profile keeps the link
			remove_by_text_unlinks_item: settings
				.value(REMOVE_BY_TEXT)
				.unwrap_or(stock.remove_by_text_unlinks_item),
			// pzr:quirk Q334 faithful.items.random-colour-skips-last the random colour function never draws the last named colour; the clean profile draws from all of them
			random_colour_skips_last: settings
				.value(RANDOM_COLOUR_SKIPS_LAST)
				.unwrap_or(stock.random_colour_skips_last),
			// pzr:quirk Q335 faithful.items.fabric-lipstick-colours fabric rolls and yarn take the lipstick colours; the clean profile uses the fabric roll colours
			fabric_colour_uses_lipstick_table: settings
				.value(FABRIC_LIPSTICK_COLOURS)
				.unwrap_or(stock.fabric_colour_uses_lipstick_table),
			// pzr:quirk Q336 faithful.items.clipping-translated-name a recipe clipping keeps the recipe's translated name in its learned list; the clean profile keeps the recipe id
			clipping_learns_translated_name: settings
				.value(CLIPPING_TRANSLATED_NAME)
				.unwrap_or(stock.clipping_learns_translated_name),
			// pzr:quirk Q337 faithful.items.magazine-date-range a magazine's date ignores its first year and limits only the year 1993; the clean profile honours the first year and limits the start year
			magazine_date_ignores_first_year: settings
				.value(MAGAZINE_DATE_RANGE)
				.unwrap_or(stock.magazine_date_ignores_first_year),
			..stock
		}
	}
}

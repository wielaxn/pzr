//! The original's odd behaviours in items and containers that this crate keeps by default, one switch each
//! (docs/parity/fixes.md rows Q083 to Q087; docs/design/engine-settings.md). Every field is `true` for the faithful
//! behaviour, so `Quirks::default()` reproduces the original. A `false` field turns on the plain rule named in its
//! comment. Nothing here reads the settings file yet: the caller passes the value.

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
}

impl Default for Quirks {
	fn default() -> Self {
		Quirks {
			fluid_shrink_depends_on_last_read: true,
			drainable_counts_below_zero: true,
			empty_blend_list_allows_everything: true,
			fluid_amount_snaps_to_capacity: true,
			cooked_food_ignores_spoilage: true,
		}
	}
}

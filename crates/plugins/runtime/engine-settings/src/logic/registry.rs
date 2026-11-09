//! The registry made of every owner's declarations.

use pz_settings::Registry;

use crate::logic::owners::{KEY_OWNERS, NUMBER_OWNERS, STOCK_KEY_OWNERS, SWITCH_OWNERS};

/// The registry of the whole engine: every switch, number and key action of every owner. The declarations are constants, so a mistake in
/// them (a duplicate id or slug) is a bug of the build and shows in this crate's tests, not at run time.
pub fn engine_registry() -> Registry {
	Registry::new(SWITCH_OWNERS)
		.expect("the declared switches are well formed and unique (checked by this crate's tests)")
		.with_numbers(NUMBER_OWNERS)
		.with_keys(KEY_OWNERS)
		.with_stock_keys(STOCK_KEY_OWNERS)
}

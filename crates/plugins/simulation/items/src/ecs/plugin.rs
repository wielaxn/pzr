//! The items plugin: gives an app its item store, fluid tanks, item scripts and accept rule.

use std::sync::Arc;

use pz_entities::{Plugin, PluginCtx};
use pz_stages::insert_unless_present;

use crate::ecs::resources::accept_rule::AcceptRule;
use crate::ecs::resources::item_data::ItemData;
use crate::logic::environment::ItemEnvironment;
use crate::logic::fluid_tanks::FluidTanks;
use crate::logic::inventory::ItemStore;
use crate::logic::quirks::Quirks;
use crate::logic::tunables::Tunables;

/// Gives an app an [`ItemStore`], [`FluidTanks`], [`ItemData`] and [`AcceptRule`], each unless the host inserted its own first.
///
/// The quirks and the gameplay numbers are the startup step: they are given when the plugin value is made, because a plugin has no
/// startup stage of its own.
pub struct ItemsPlugin {
	quirks: Quirks,
	tunables: Tunables,
	item_data: Option<Arc<ItemEnvironment>>,
}

impl ItemsPlugin {
	/// A plugin for a world with these quirks and gameplay numbers and no item scripts.
	pub fn new(
		quirks: Quirks,
		tunables: Tunables,
	) -> ItemsPlugin {
		ItemsPlugin {
			quirks,
			tunables,
			item_data: None,
		}
	}

	/// The same plugin with the item scripts and fluids that make items by name.
	pub fn with_item_data(
		mut self,
		item_data: Arc<ItemEnvironment>,
	) -> ItemsPlugin {
		self.item_data = Some(item_data);
		self
	}
}

impl Plugin for ItemsPlugin {
	fn build(
		&self,
		ctx: &mut PluginCtx<'_>,
	) {
		insert_unless_present(ctx, ItemStore::with_tunables(self.quirks, self.tunables));
		insert_unless_present(ctx, FluidTanks::new(self.quirks));
		insert_unless_present(ctx, ItemData(self.item_data.clone()));
		insert_unless_present(ctx, AcceptRule::default());
	}
}

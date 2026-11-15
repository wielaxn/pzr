//! The loaded items and the problems met while loading them (spec: data.items.api.001).

use std::collections::HashMap;
use std::sync::Arc;

use super::item::{ItemScript, MODULE_SEPARATOR};
pub use pz_data::script::LoadProblem;

/// The module an unqualified full type is looked up in (item-scripts.md, Ranges and edge cases).
const DEFAULT_MODULE: &str = "Base";

/// The items that loaded, and what went wrong on the way.
#[derive(Debug, Clone, Default)]
pub struct ItemLoad {
	pub catalog: ItemCatalog,
	pub problems: Vec<LoadProblem>,
	/// How many registry ids the items took: every full type seen, removed and unregistered ones included.
	/// Entity scripts are numbered after them (item-derived-properties R2).
	pub registry_len: u32,
}

/// Every registered item, found by full type (`getScriptManager():getItem` and `getAllItems`).
///
/// A copy of the catalog shares the items with the catalog it was made from; changing one of them (only the linking of the recipes does) copies
/// the items first.
// pzr:opt D421 a copy of the item catalog shares the items instead of copying them, so the client's item book and the item environment hold them once (client memory, boot probe rows)
#[derive(Debug, Clone, Default)]
pub struct ItemCatalog {
	items: Arc<Vec<ItemScript>>,
	by_full_type: Arc<HashMap<String, usize>>,
}

impl ItemCatalog {
	pub(super) fn new(items: Vec<ItemScript>) -> ItemCatalog {
		let by_full_type = items
			.iter()
			.enumerate()
			.map(|(i, item)| (item.full_type(), i))
			.collect();
		ItemCatalog {
			items: Arc::new(items),
			by_full_type: Arc::new(by_full_type),
		}
	}

	/// The item with this full type; a type without a module is looked up in `Base`. Case-sensitive.
	pub fn get(&self, full_type: &str) -> Option<&ItemScript> {
		let index = match self.by_full_type.get(full_type) {
			Some(&index) => Some(index),
			None if !full_type.contains(MODULE_SEPARATOR) => self
				.by_full_type
				.get(&format!("{DEFAULT_MODULE}{MODULE_SEPARATOR}{full_type}"))
				.copied(),
			None => None,
		};
		index.map(|i| &self.items[i])
	}

	/// The item with exactly this full type, for changing its recipe values at linking.
	pub(crate) fn get_exact_mut(&mut self, full_type: &str) -> Option<&mut ItemScript> {
		let index = *self.by_full_type.get(full_type)?;
		Some(&mut Arc::make_mut(&mut self.items)[index])
	}

	/// Every item, in the order of its first definition.
	pub fn all(&self) -> &[ItemScript] {
		&self.items
	}

	/// Number of items.
	pub fn len(&self) -> usize {
		self.items.len()
	}

	/// True when no item loaded.
	pub fn is_empty(&self) -> bool {
		self.items.is_empty()
	}
}

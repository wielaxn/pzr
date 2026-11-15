//! R7: which items a container takes. A container takes an item unless its category rule or its accept function says no. The accept function is
//! shipped Lua, so the engine asks whoever drives the call ([`ItemAcceptor`]); this file decides when to ask and what the container remembers.

use super::acceptor::ItemAcceptor;
use super::container::Holder;
use super::ids::{ContainerId, ItemId};
use super::item_class::ItemClass;
use super::store::ItemStore;

impl ItemStore {
	/// `getAcceptItemFunction`: the function set on the container, else the one the script of the bag the container is in names.
	pub fn accept_function_of(
		&self,
		container: ContainerId,
	) -> Option<&str> {
		let own = self.container(container);
		match (&own.accept_function, own.holder()) {
			(Some(function), _) => Some(function),
			(None, Holder::Item(bag)) => self.item(*bag).accept_function(),
			(None, _) => None,
		}
	}

	/// `setAcceptItemFunction`: the container asks this function from now on; none takes the function away.
	pub fn set_accept_function(
		&mut self,
		container: ContainerId,
		function: Option<String>,
	) {
		self.container_mut(container).accept_function = function;
	}

	/// `setOnlyAcceptCategory`: the container takes only items of this category; none takes every category.
	pub fn set_only_accept_category(
		&mut self,
		container: ContainerId,
		category: Option<String>,
	) {
		self.container_mut(container).only_accept_category = category;
	}

	/// R7: whether the engine's own rules let the item in, before any accept function is asked: an animal item goes into no container (measured on a bag,
	/// a key ring, a wallet, a free container and a character's inventory), and a container with an only-accept category takes that category alone.
	pub fn engine_allows(
		&self,
		container: ContainerId,
		item: ItemId,
	) -> bool {
		let item = self.item(item);
		if item.class() == ItemClass::Animal {
			return false;
		}
		match self.container(container).only_accept_category() {
			Some(category) => item.category_name() == category,
			None => true,
		}
	}

	/// R7 `isItemAllowed` for callers that answer accept functions in Rust: the engine's rules, then the function for a container inside a bag item.
	/// A caller that runs the shipped function asks [`ItemStore::engine_allows`] and [`ItemStore::accept_function_of`] itself.
	pub fn is_item_allowed(
		&self,
		container: ContainerId,
		item: ItemId,
		acceptor: &dyn ItemAcceptor,
	) -> bool {
		if !self.engine_allows(container, item) {
			return false;
		}
		let (Some(function), Some(bag)) =
			(self.accept_function_of(container), self.containing_item(container))
		else {
			return true;
		};
		acceptor.accepts(function, self.item(bag), self.item(item))
	}
}

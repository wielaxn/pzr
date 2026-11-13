//! What a script said about a container it made: its parent object and its source square (`ItemContainer.new(name, square, parent)`, CO11). The
//! store knows nothing of Lua objects, so these two answers live beside it, keyed by container.

use std::cell::RefCell;
use std::collections::HashMap;

use pz_items::inventory::ContainerId;

use crate::support::target::{Square, Target};

/// Where a script put a container.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Place {
	parent: Option<Target>,
	square: Option<Square>,
}

/// The places of the containers of one host.
#[derive(Default)]
pub struct ContainerPlaces {
	places: RefCell<HashMap<ContainerId, Place>>,
}

impl ContainerPlaces {
	/// Records the parent and the source square the container was made with.
	pub fn record(
		&self,
		container: ContainerId,
		parent: Option<Target>,
		square: Option<Square>,
	) {
		self.places.borrow_mut().insert(
			container,
			Place {
				parent,
				square,
			},
		);
	}

	/// `getParent` of a container a script made.
	pub fn parent(
		&self,
		container: ContainerId,
	) -> Option<Target> {
		self.places.borrow().get(&container)?.parent
	}

	/// `getSourceGrid` of a container a script made.
	pub fn square(
		&self,
		container: ContainerId,
	) -> Option<Square> {
		self.places.borrow().get(&container)?.square
	}
}

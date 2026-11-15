//! The containers of map objects: made from what the object's sprite says (spec containers-moveables.md C1 to C3) and marked looted by the pane.

use super::container::{Container, Holder, SpriteContainerFacts};
use super::ids::ContainerId;
use super::store::ItemStore;

/// What a sprite says about one container of its object.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectContainerMake {
	/// The container's type text.
	pub kind: String,
	pub capacity: i32,
	pub fridge: bool,
	pub freezer: bool,
	pub facts: SpriteContainerFacts,
}

impl ItemStore {
	/// A container made for a map object from its sprite: the type, capacity, fridge and freezer flags and the sounds and places the sprite names. It
	/// starts empty and unexplored, on its own (the object that owns it is the caller's link).
	pub fn add_object_container(
		&mut self,
		make: ObjectContainerMake,
	) -> ContainerId {
		let mut container = Container::new(Holder::Free, make.capacity);
		container.container_type = make.kind;
		container.fridge = make.fridge;
		container.freezer = make.freezer;
		container.sprite_facts = Some(Box::new(make.facts));
		self.push_container(container)
	}

	/// `setCustomName`: names the container, or takes the name away with `None`.
	pub fn set_container_custom_name(
		&mut self,
		container: ContainerId,
		name: Option<String>,
	) {
		self.container_mut(container).custom_name = name;
	}

	/// `setHasBeenLooted`.
	pub fn set_container_looted(
		&mut self,
		container: ContainerId,
		looted: bool,
	) {
		self.container_mut(container).looted = looted;
	}
}

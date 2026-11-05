//! Structural changes recorded during a phase and applied at its end.
//!
//! Spawning, despawning and adding or removing components while a query is running would invalidate it, so
//! phases record those changes here and the tick loop applies them at the phase boundary with
//! [`Entities::apply`](crate::Entities::apply). A command that names an entity despawned in the meantime is
//! dropped: it never touches whatever reuses the slot.

use crate::handle::{EntityId, Handle, check_kind};
use crate::kind::Kind;
use crate::store::{Component, Tag};
use crate::{Bundle, EntityError};

/// A list of changes to apply later, in the order they were recorded.
#[derive(Default)]
pub struct Commands {
	buffer: hecs::CommandBuffer,
}

impl Commands {
	/// An empty list.
	pub fn new() -> Self {
		Self::default()
	}

	/// Records the spawn of an entity of kind `K`. Nothing sees it before the boundary.
	pub fn spawn<K: Kind, B: Bundle>(&mut self, components: B) {
		self.buffer.spawn(components.into_storage::<K>());
	}

	/// Records the spawn of the entity that [`Entities::reserve`](crate::Entities::reserve) named, so other
	/// components recorded in the same phase can already refer to it. `WrongKind` if the handle was reserved
	/// for another kind.
	pub fn spawn_reserved<K: Kind, B: Bundle>(
		&mut self,
		reserved: Handle,
		components: B,
	) -> Result<(), EntityError> {
		check_kind(reserved.kind(), K::KIND)?;
		self.buffer
			.insert(reserved.id(), components.into_storage::<K>());
		Ok(())
	}

	/// Records a despawn.
	pub fn despawn(&mut self, id: EntityId) {
		self.buffer.despawn(id);
	}

	/// Records adding a component, or replacing the one the entity has.
	pub fn insert<C: Component>(&mut self, id: EntityId, component: C) {
		self.buffer.insert_one(id, component);
	}

	/// Records removing a component. Applying it to an entity without that component does nothing.
	pub fn remove<C: Component>(&mut self, id: EntityId) {
		self.buffer.remove_one::<C>(id);
	}

	/// Records adding a tag.
	pub fn add_tag<T: Tag>(&mut self, id: EntityId) {
		self.buffer.insert_one(id, T::default());
	}

	/// Records removing a tag.
	pub fn remove_tag<T: Tag>(&mut self, id: EntityId) {
		self.buffer.remove_one::<T>(id);
	}

	pub(crate) fn run_on(&mut self, world: &mut hecs::World) {
		self.buffer.run_on(world);
	}
}

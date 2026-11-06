//! Structural changes recorded during a phase and applied at its end.
//!
//! Spawning, despawning and adding or removing components while a query is running would invalidate it, so
//! phases record those changes here and the tick loop applies them at the phase boundary with
//! [`Entities::apply`](crate::Entities::apply). A command that names an entity despawned in the meantime is
//! dropped: it never touches whatever reuses the slot.

use crate::directory::Identity;
use crate::handle::{EntityId, Handle, check_kind};
use crate::kind::Kind;
use crate::store::{Component, Tag};
use crate::{Bundle, EntityError};

/// A list of changes to apply later, in the order they were recorded.
#[derive(Default)]
pub struct Commands {
	buffer: hecs::CommandBuffer,
	/// How many spawns the buffer holds; the store gives each its place in the directory after applying them.
	spawns: usize,
	/// The entities the buffer despawns, so the store can free their directory slots.
	despawns: Vec<EntityId>,
}

impl Commands {
	/// An empty list.
	pub fn new() -> Self {
		Self::default()
	}

	/// Records the spawn of an entity of kind `K`. Nothing sees it before the boundary.
	pub fn spawn<K: Kind, B: Bundle>(&mut self, components: B) {
		self.buffer
			.spawn(components.into_storage::<K>(Identity::unassigned(K::KIND)));
		self.spawns += 1;
	}

	/// Records the spawn of the entity that [`Entities::reserve`](crate::Entities::reserve) named, so other
	/// components recorded in the same phase can already refer to its handle. `WrongKind` if the handle was reserved
	/// for another kind.
	pub fn spawn_reserved<K: Kind, B: Bundle>(
		&mut self,
		reserved: Handle,
		components: B,
	) -> Result<(), EntityError> {
		check_kind(reserved.kind(), K::KIND)?;
		self.buffer
			.spawn(components.into_storage::<K>(Identity::of_handle(reserved)));
		self.spawns += 1;
		Ok(())
	}

	/// Records a despawn.
	pub fn despawn(&mut self, id: EntityId) {
		self.buffer.despawn(id);
		self.despawns.push(id);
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

	/// The identities of the entities this list will despawn, read before it runs.
	pub(crate) fn identities_of_despawns(&mut self, world: &hecs::World) -> Vec<Identity> {
		let ids = std::mem::take(&mut self.despawns);
		ids.into_iter()
			.filter_map(|id| world.get::<&Identity>(id).ok().map(|identity| *identity))
			.collect()
	}

	/// How many spawns were recorded since the last call; resets the count.
	pub(crate) fn take_spawn_count(&mut self) -> usize {
		std::mem::take(&mut self.spawns)
	}

	pub(crate) fn run_on(&mut self, world: &mut hecs::World) {
		self.buffer.run_on(world);
	}
}

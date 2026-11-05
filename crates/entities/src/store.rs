//! The entity store: every entity and its components.
//!
//! Update phases take `&mut Entities` and use [`Entities::query_mut`] and [`Entities::get_mut`], so two
//! conflicting borrows are compile errors. The shared forms ([`Entities::query`], [`Entities::get`]) check
//! borrows at run time and panic on a conflict; use them only in read-only phases and in parallel phases whose
//! component sets are disjoint by construction. Structural changes during a phase go through
//! [`Commands`](crate::Commands) and are applied at the phase boundary by [`Entities::apply`].

use crate::commands::Commands;
use crate::handle::{EntityId, Handle, check_kind};
use crate::kind::{EntityKind, Kind, KindTag};
use crate::{Bundle, EntityError};

pub use hecs::{
	Entity, Or, Query, QueryBorrow, QueryMut, Ref as ComponentRef, Satisfies, With, Without,
};

/// Plain data that can live on an entity.
pub trait Component: hecs::Component {}
impl<T: hecs::Component> Component for T {}

/// A zero-size marker component that is added and removed often, such as "is crawling".
pub trait Tag: Component + Default {}
impl<T: Component + Default> Tag for T {}

/// The simulation's entities and their components.
#[derive(Default)]
pub struct Entities {
	world: hecs::World,
}

impl Entities {
	/// An empty store.
	pub fn new() -> Self {
		Self::default()
	}

	/// How many entities are alive.
	pub fn len(&self) -> u32 {
		self.world.len()
	}

	/// True when no entity is alive.
	pub fn is_empty(&self) -> bool {
		self.world.is_empty()
	}

	/// Spawns an entity of kind `K` with the given components and returns its handle.
	pub fn spawn<K: Kind, B: Bundle>(&mut self, components: B) -> Handle {
		let id = self.world.spawn(components.into_storage::<K>());
		Handle::new(id, K::KIND)
	}

	/// Despawns an entity at once. Inside a phase, record the despawn in [`Commands`] instead.
	pub fn despawn(&mut self, id: EntityId) -> Result<(), EntityError> {
		Ok(self.world.despawn(id)?)
	}

	/// True while the id names a live entity.
	pub fn contains(&self, id: EntityId) -> bool {
		self.world.contains(id)
	}

	/// The kind of a live entity.
	pub fn kind_of(&self, id: EntityId) -> Result<EntityKind, EntityError> {
		let tag = self.world.get::<&KindTag>(id)?;
		Ok(tag.0)
	}

	/// The handle of a live entity, for passing to Lua or the network.
	pub fn handle_of(&self, id: EntityId) -> Result<Handle, EntityError> {
		Ok(Handle::new(id, self.kind_of(id)?))
	}

	/// Checks a handle and returns the id inside it: `Stale` if the entity is gone, `WrongKind` if the entity
	/// now at that id is not of the kind the handle claims.
	pub fn resolve(&self, handle: Handle) -> Result<EntityId, EntityError> {
		check_kind(handle.kind(), self.kind_of(handle.id())?)?;
		Ok(handle.id())
	}

	/// Reads one component. The guard is a run-time borrow: do not hold it across a call that takes the same
	/// component mutably.
	pub fn get<T: Component>(&self, id: EntityId) -> Result<ComponentRef<'_, T>, EntityError> {
		Ok(self.world.get::<&T>(id)?)
	}

	/// Changes one component. Exclusive access is checked at compile time.
	pub fn get_mut<T: Component>(&mut self, id: EntityId) -> Result<&mut T, EntityError> {
		Ok(self.world.query_one_mut::<&mut T>(id)?)
	}

	/// True when the live entity carries the tag; false for a stale id.
	pub fn has_tag<T: Tag>(&self, id: EntityId) -> bool {
		self.world.satisfies::<&T>(id)
	}

	/// Adds a tag at once. Only between phases; inside a phase use [`Commands::add_tag`].
	pub fn add_tag<T: Tag>(&mut self, id: EntityId) -> Result<(), EntityError> {
		Ok(self.world.insert_one(id, T::default())?)
	}

	/// Removes a tag at once; `Ok(false)` if the entity did not have it.
	pub fn remove_tag<T: Tag>(&mut self, id: EntityId) -> Result<bool, EntityError> {
		match self.world.remove_one::<T>(id) {
			Ok(_) => Ok(true),
			Err(hecs::ComponentError::MissingComponent(_)) => Ok(false),
			Err(hecs::ComponentError::NoSuchEntity) => Err(EntityError::Stale),
		}
	}

	/// Shared query. Several may run at once (parallel phases); a conflict panics.
	pub fn query<Q: Query>(&self) -> QueryBorrow<'_, Q> {
		self.world.query::<Q>()
	}

	/// Exclusive query. Conflicts are compile errors.
	pub fn query_mut<Q: Query>(&mut self) -> QueryMut<'_, Q> {
		self.world.query_mut::<Q>()
	}

	/// The ids of every live entity of kind `K`, in storage order.
	pub fn ids_of_kind<K: Kind>(&self) -> Vec<EntityId> {
		self.world.query::<With<Entity, &K>>().iter().collect()
	}

	/// Hands out the handle of an entity that [`Commands::spawn_reserved`] will create later. The entity is
	/// invisible to queries until the commands are applied.
	pub fn reserve<K: Kind>(&self) -> Handle {
		Handle::new(self.world.reserve_entity(), K::KIND)
	}

	/// Applies the recorded commands in order and empties the buffer. Phase boundaries only. Commands that
	/// name a despawned entity are dropped.
	pub fn apply(&mut self, commands: &mut Commands) {
		commands.run_on(&mut self.world);
	}
}

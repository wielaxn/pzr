//! The entity store: every entity and its components.
//!
//! Entities live in shards (the baseline has one) and are named two ways. A [`Handle`] is the stable name that Lua
//! and the network hold: it survives [`Entities::migrate`] and is checked through the directory. An [`EntityId`]
//! is the quick name inside one shard: queries yield it, deferred commands take it, and it is valid until the
//! entity is despawned or migrates. The id-based methods (`get`, `get_mut`, `query`, `apply` and the others that
//! take an [`EntityId`] or no entity at all) address the main shard, which is the only shard of the baseline; the
//! handle-based methods find the right shard themselves.
//!
//! Update phases take `&mut Entities` and use [`Entities::query_mut`] and [`Entities::get_mut`], so two
//! conflicting borrows are compile errors. The shared forms ([`Entities::query`], [`Entities::get`]) check
//! borrows at run time and panic on a conflict; use them only in read-only phases and in parallel phases whose
//! component sets are disjoint by construction. Structural changes during a phase go through
//! [`Commands`](crate::Commands) and are applied at the phase boundary by [`Entities::apply`].

use crate::commands::Commands;
use crate::directory::{Directory, Identity, Location};
use crate::handle::{EntityId, Handle};
use crate::kind::{EntityKind, Kind};
use crate::shard::ShardId;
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
pub struct Entities {
	shards: Vec<hecs::World>,
	directory: Directory,
}

impl Default for Entities {
	fn default() -> Self {
		Entities::new()
	}
}

impl Entities {
	/// An empty store with one shard.
	pub fn new() -> Self {
		Entities::with_shards(1)
	}

	/// An empty store with `count` shards (at least one).
	pub fn with_shards(count: u16) -> Self {
		Entities {
			shards: (0..count.max(1)).map(|_| hecs::World::new()).collect(),
			directory: Directory::default(),
		}
	}

	/// How many shards the store has.
	pub fn shard_count(&self) -> usize {
		self.shards.len()
	}

	/// How many entities are alive, in all shards.
	pub fn len(&self) -> u32 {
		self.shards.iter().map(hecs::World::len).sum()
	}

	/// True when no entity is alive.
	pub fn is_empty(&self) -> bool {
		self.len() == 0
	}

	/// How many entities live in one shard.
	pub fn shard_len(&self, shard: ShardId) -> Result<u32, EntityError> {
		Ok(self.shard(shard)?.len())
	}

	/// Spawns an entity of kind `K` into the main shard with the given components and returns its handle.
	pub fn spawn<K: Kind, B: Bundle>(&mut self, components: B) -> Handle {
		self.spawn_in::<K, B>(ShardId::MAIN, components)
			.expect("the main shard always exists")
	}

	/// Spawns an entity of kind `K` into a chosen shard.
	pub fn spawn_in<K: Kind, B: Bundle>(
		&mut self,
		shard: ShardId,
		components: B,
	) -> Result<Handle, EntityError> {
		let world = self
			.shards
			.get_mut(shard.index())
			.ok_or(EntityError::UnknownShard)?;
		let (slot, generation) = self.directory.claim();
		let identity = Identity {
			kind: K::KIND,
			slot,
			generation,
		};
		let local = world.spawn(components.into_storage::<K>(identity));
		self.directory
			.set_live(slot, K::KIND, Location { shard, local });
		Ok(identity.handle())
	}

	/// Despawns an entity of the main shard at once. Inside a phase, record the despawn in [`Commands`] instead.
	pub fn despawn(&mut self, id: EntityId) -> Result<(), EntityError> {
		let main = &mut self.shards[ShardId::MAIN.index()];
		let identity = *main.get::<&Identity>(id)?;
		main.despawn(id)?;
		self.directory.free(identity.slot, identity.generation);
		Ok(())
	}

	/// Despawns the entity a handle names, wherever it is stored.
	pub fn despawn_handle(&mut self, handle: Handle) -> Result<(), EntityError> {
		let location = self.directory.locate(handle)?;
		self.shards[location.shard.index()].despawn(location.local)?;
		self.directory.free(handle.slot(), handle.generation());
		Ok(())
	}

	/// True while the id names a live entity of the main shard.
	pub fn contains(&self, id: EntityId) -> bool {
		self.shards[ShardId::MAIN.index()].contains(id)
	}

	/// True while the handle names a live entity of the kind it claims.
	pub fn is_alive(&self, handle: Handle) -> bool {
		self.directory.is_alive(handle)
	}

	/// The kind of a live entity of the main shard.
	pub fn kind_of(&self, id: EntityId) -> Result<EntityKind, EntityError> {
		Ok(self.identity_of(id)?.kind)
	}

	/// The handle of a live entity of the main shard, for passing to Lua or the network.
	pub fn handle_of(&self, id: EntityId) -> Result<Handle, EntityError> {
		let identity = self.identity_of(id)?;
		if identity.is_assigned() {
			Ok(identity.handle())
		} else {
			Err(EntityError::Stale)
		}
	}

	fn identity_of(&self, id: EntityId) -> Result<Identity, EntityError> {
		Ok(*self.shards[ShardId::MAIN.index()].get::<&Identity>(id)?)
	}

	/// Checks a handle and returns the entity's id inside its shard: `Stale` if the entity is gone, `WrongKind`
	/// if the entity now at that slot is not of the kind the handle claims. In the baseline the shard is the
	/// main shard, so the id works with [`get`](Entities::get) and the other id-based methods. After
	/// [`migrate`](Entities::migrate) the id belongs to the new shard, so use [`locate`](Entities::locate) or
	/// the handle-based methods then.
	pub fn resolve(&self, handle: Handle) -> Result<EntityId, EntityError> {
		Ok(self.directory.locate(handle)?.local)
	}

	/// Checks a handle and returns where the entity is: its shard and its id inside it.
	pub fn locate(&self, handle: Handle) -> Result<Location, EntityError> {
		self.directory.locate(handle)
	}

	/// The shard the handle's entity lives in.
	pub fn shard_of(&self, handle: Handle) -> Result<ShardId, EntityError> {
		Ok(self.directory.locate(handle)?.shard)
	}

	/// Moves an entity, with all its components, to another shard. The handle, and every dirty mark and Lua
	/// reference made from it, stays valid; the entity's id inside a shard changes. Phase boundaries only.
	pub fn migrate(&mut self, handle: Handle, to: ShardId) -> Result<(), EntityError> {
		let from = self.directory.locate(handle)?;
		if to.index() >= self.shards.len() {
			return Err(EntityError::UnknownShard);
		}
		if to == from.shard {
			return Ok(());
		}
		let (source, destination) =
			two_shards_mut(&mut self.shards, from.shard.index(), to.index());
		let departing = source.take(from.local)?;
		let arrived = destination.spawn(departing);
		self.directory.relocate(
			handle.slot(),
			Location {
				shard: to,
				local: arrived,
			},
		);
		Ok(())
	}

	/// Reads one component of the entity a handle names, wherever it is stored.
	pub fn get_by_handle<T: Component>(
		&self,
		handle: Handle,
	) -> Result<ComponentRef<'_, T>, EntityError> {
		let location = self.directory.locate(handle)?;
		Ok(self.shards[location.shard.index()].get::<&T>(location.local)?)
	}

	/// Changes one component of the entity a handle names, wherever it is stored.
	pub fn get_mut_by_handle<T: Component>(
		&mut self,
		handle: Handle,
	) -> Result<&mut T, EntityError> {
		let location = self.directory.locate(handle)?;
		Ok(self.shards[location.shard.index()].query_one_mut::<&mut T>(location.local)?)
	}

	/// Reads one component of an entity of the main shard. The guard is a run-time borrow: do not hold it across
	/// a call that takes the same component mutably.
	pub fn get<T: Component>(&self, id: EntityId) -> Result<ComponentRef<'_, T>, EntityError> {
		Ok(self.shards[ShardId::MAIN.index()].get::<&T>(id)?)
	}

	/// Changes one component of an entity of the main shard. Exclusive access is checked at compile time.
	pub fn get_mut<T: Component>(&mut self, id: EntityId) -> Result<&mut T, EntityError> {
		Ok(self.shards[ShardId::MAIN.index()].query_one_mut::<&mut T>(id)?)
	}

	/// True when the live entity carries the tag; false for a stale id.
	pub fn has_tag<T: Tag>(&self, id: EntityId) -> bool {
		self.shards[ShardId::MAIN.index()].satisfies::<&T>(id)
	}

	/// Adds a tag at once. Only between phases; inside a phase use [`Commands::add_tag`].
	pub fn add_tag<T: Tag>(&mut self, id: EntityId) -> Result<(), EntityError> {
		Ok(self.shards[ShardId::MAIN.index()].insert_one(id, T::default())?)
	}

	/// Removes a tag at once; `Ok(false)` if the entity did not have it.
	pub fn remove_tag<T: Tag>(&mut self, id: EntityId) -> Result<bool, EntityError> {
		match self.shards[ShardId::MAIN.index()].remove_one::<T>(id) {
			Ok(_) => Ok(true),
			Err(hecs::ComponentError::MissingComponent(_)) => Ok(false),
			Err(hecs::ComponentError::NoSuchEntity) => Err(EntityError::Stale),
		}
	}

	/// Shared query over the main shard. Several may run at once (parallel phases); a conflict panics.
	pub fn query<Q: Query>(&self) -> QueryBorrow<'_, Q> {
		self.shards[ShardId::MAIN.index()].query::<Q>()
	}

	/// Exclusive query over the main shard. Conflicts are compile errors.
	pub fn query_mut<Q: Query>(&mut self) -> QueryMut<'_, Q> {
		self.shards[ShardId::MAIN.index()].query_mut::<Q>()
	}

	/// The ids of every live entity of kind `K` in the main shard, in storage order.
	pub fn ids_of_kind<K: Kind>(&self) -> Vec<EntityId> {
		self.shards[ShardId::MAIN.index()]
			.query::<With<Entity, &K>>()
			.iter()
			.collect()
	}

	/// Hands out the handle of an entity that [`Commands::spawn_reserved`] will create later. The entity is
	/// invisible to queries and its handle is `Stale` until the commands are applied. A reservation that is never
	/// spawned keeps its directory slot for the life of the store.
	pub fn reserve<K: Kind>(&self) -> Handle {
		self.directory.reserve(K::KIND)
	}

	/// Applies the recorded commands in order and empties the buffer. Phase boundaries only. Commands that
	/// name a despawned entity are dropped. They address the main shard.
	pub fn apply(&mut self, commands: &mut Commands) {
		self.directory.record_reservations();
		let main = &mut self.shards[ShardId::MAIN.index()];
		let despawning = commands.identities_of_despawns(main);
		let spawned = commands.take_spawn_count();
		commands.run_on(main);
		self.register_spawned(spawned);
		self.free_despawned(despawning);
	}

	/// Gives the entities that deferred spawns created their place in the directory.
	fn register_spawned(&mut self, mut pending: usize) {
		let main = &mut self.shards[ShardId::MAIN.index()];
		for (local, identity) in main.query_mut::<(Entity, &mut Identity)>() {
			if pending == 0 {
				break;
			}
			let location = Location {
				shard: ShardId::MAIN,
				local,
			};
			if !identity.is_assigned() {
				let (slot, generation) = self.directory.claim();
				identity.slot = slot;
				identity.generation = generation;
			} else if !self.directory.is_reserved(identity.slot) {
				continue;
			}
			self.directory
				.set_live(identity.slot, identity.kind, location);
			pending -= 1;
		}
	}

	/// Frees the directory slots of entities that deferred despawns removed.
	fn free_despawned(&mut self, despawning: Vec<Identity>) {
		for identity in despawning {
			let handle = identity.handle();
			let still_alive = self
				.directory
				.locate(handle)
				.is_ok_and(|location| self.shards[location.shard.index()].contains(location.local));
			if !still_alive {
				self.directory.free(identity.slot, identity.generation);
			}
		}
	}

	fn shard(&self, shard: ShardId) -> Result<&hecs::World, EntityError> {
		self.shards
			.get(shard.index())
			.ok_or(EntityError::UnknownShard)
	}
}

/// Two different shards at once.
fn two_shards_mut(
	shards: &mut [hecs::World],
	first: usize,
	second: usize,
) -> (&mut hecs::World, &mut hecs::World) {
	debug_assert_ne!(first, second);
	if first < second {
		let (low, high) = shards.split_at_mut(second);
		(&mut low[first], &mut high[0])
	} else {
		let (low, high) = shards.split_at_mut(first);
		(&mut high[0], &mut low[second])
	}
}

//! Sketch of the `pz-entities` facade, implemented only as far as the spike needs.
//!
//! Callers see `EntityId`, `Bundle`, `Tag`, `Entities`, `Commands`, `EventQueue` and `DirtySet`. The storage
//! library appears in two places only: the query type parameters (re-exported below) and the sealed-in-spirit
//! bound on `Bundle::Parts`.

// The facade sketch exposes a little more than the spike calls.
#![allow(dead_code)]

use std::num::NonZeroU64;

use hecs::{CommandBuffer, Entity, World};

pub use hecs::{QueryBorrow, QueryMut, Satisfies, With};

/// Opaque generational handle to one entity. Stays valid as a value after the entity is despawned; every
/// operation on a despawned entity reports `AccessError::Stale`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EntityId(NonZeroU64);

impl EntityId {
    /// Lossless form for Lua handles and the wire: never zero, so `0` can mean "no entity".
    pub fn to_raw(self) -> u64 {
        self.0.get()
    }

    /// Rebuilds a handle from `to_raw`; `None` for values that can never be a handle (zero, generation zero).
    pub fn from_raw(raw: u64) -> Option<Self> {
        Entity::from_bits(raw).map(Self::from_backend)
    }

    pub(crate) fn from_backend(e: Entity) -> Self {
        Self(e.to_bits())
    }

    pub(crate) fn to_backend(self) -> Entity {
        Entity::from_bits(self.0.get()).expect("an EntityId always holds valid entity bits")
    }

    /// Slot index and generation, for side tables keyed by entity (see `DirtySet`).
    pub(crate) fn slot_and_generation(self) -> (usize, u32) {
        ((self.0.get() as u32) as usize, (self.0.get() >> 32) as u32)
    }
}

/// Why an access by handle failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccessError {
    /// The entity was despawned (or never existed in this world).
    Stale,
    /// The entity is alive but lacks the component.
    Missing,
}

impl From<hecs::NoSuchEntity> for AccessError {
    fn from(_: hecs::NoSuchEntity) -> Self {
        Self::Stale
    }
}

impl From<hecs::ComponentError> for AccessError {
    fn from(e: hecs::ComponentError) -> Self {
        match e {
            hecs::ComponentError::NoSuchEntity => Self::Stale,
            hecs::ComponentError::MissingComponent(_) => Self::Missing,
        }
    }
}

impl From<hecs::QueryOneError> for AccessError {
    fn from(e: hecs::QueryOneError) -> Self {
        match e {
            hecs::QueryOneError::NoSuchEntity => Self::Stale,
            hecs::QueryOneError::Unsatisfied => Self::Missing,
        }
    }
}

/// Plain data that can live on an entity.
pub trait Component: hecs::Component {}
impl<T: hecs::Component> Component for T {}

/// A zero-size marker component that is added and removed often.
pub trait Tag: Component + Default {}
impl<T: Component + Default> Tag for T {}

/// A typed set of components spawned together.
pub trait Bundle {
    /// The backend's tuple form of the components.
    type Parts: hecs::DynamicBundle;
    /// Splits the bundle into its components.
    fn into_parts(self) -> Self::Parts;
}

/// The simulation's entities and their components.
#[derive(Default)]
pub struct Entities {
    world: World,
}

impl Entities {
    /// An empty store.
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of live entities.
    pub fn len(&self) -> u32 {
        self.world.len()
    }

    /// True when no entity is alive.
    pub fn is_empty(&self) -> bool {
        self.world.is_empty()
    }

    /// Number of distinct component sets in use (archetypes); grows with tag combinations.
    pub fn layouts(&self) -> usize {
        self.world.archetypes().filter(|a| !a.is_empty()).count()
    }

    /// Spawns an entity from a typed bundle.
    pub fn spawn<B: Bundle>(&mut self, bundle: B) -> EntityId {
        EntityId::from_backend(self.world.spawn(bundle.into_parts()))
    }

    /// Despawns an entity; `Stale` if it is already gone.
    pub fn despawn(&mut self, id: EntityId) -> Result<(), AccessError> {
        Ok(self.world.despawn(id.to_backend())?)
    }

    /// True while the handle refers to a live entity.
    pub fn contains(&self, id: EntityId) -> bool {
        self.world.contains(id.to_backend())
    }

    /// Reads one component. The guard is a runtime borrow: do not hold it across a call that takes the
    /// same component mutably.
    pub fn get<T: Component>(&self, id: EntityId) -> Result<hecs::Ref<'_, T>, AccessError> {
        Ok(self.world.get::<&T>(id.to_backend())?)
    }

    /// Mutates one component; exclusive access is checked at compile time.
    pub fn get_mut<T: Component>(&mut self, id: EntityId) -> Result<&mut T, AccessError> {
        Ok(self.world.query_one_mut::<&mut T>(id.to_backend())?)
    }

    /// True when the live entity carries the tag; false for stale handles.
    pub fn has_tag<T: Tag>(&self, id: EntityId) -> bool {
        self.world.satisfies::<&T>(id.to_backend())
    }

    /// Adds a tag immediately. Only between phases; inside a phase use `Commands`.
    pub fn add_tag<T: Tag>(&mut self, id: EntityId) -> Result<(), AccessError> {
        Ok(self.world.insert_one(id.to_backend(), T::default())?)
    }

    /// Removes a tag immediately; `Ok(false)` if it was not present.
    pub fn remove_tag<T: Tag>(&mut self, id: EntityId) -> Result<bool, AccessError> {
        match self.world.remove_one::<T>(id.to_backend()) {
            Ok(_) => Ok(true),
            Err(hecs::ComponentError::MissingComponent(_)) => Ok(false),
            Err(hecs::ComponentError::NoSuchEntity) => Err(AccessError::Stale),
        }
    }

    /// Shared query; several may run at once, conflicts panic at runtime.
    pub fn query<Q: hecs::Query>(&self) -> QueryBorrow<'_, Q> {
        self.world.query::<Q>()
    }

    /// Exclusive query; conflicts are compile errors.
    pub fn query_mut<Q: hecs::Query>(&mut self) -> QueryMut<'_, Q> {
        self.world.query_mut::<Q>()
    }

    /// Hands out an id now for an entity that `Commands::spawn_reserved` will create later.
    pub fn reserve(&self) -> EntityId {
        EntityId::from_backend(self.world.reserve_entity())
    }

    /// Applies recorded commands in order. Call at phase boundaries only.
    pub fn apply(&mut self, commands: &mut Commands) {
        commands.buf.run_on(&mut self.world);
    }

    /// The backend world, for the spike's raw comparisons. Not part of the real facade.
    pub fn raw(&self) -> &World {
        &self.world
    }

    /// The backend world, mutable. Not part of the real facade.
    pub fn raw_mut(&mut self) -> &mut World {
        &mut self.world
    }
}

/// Structural changes recorded during a phase and applied at its end. Commands on a despawned entity are
/// silently dropped when applied.
#[derive(Default)]
pub struct Commands {
    buf: CommandBuffer,
}

impl Commands {
    /// An empty buffer.
    pub fn new() -> Self {
        Self::default()
    }

    /// Records a spawn.
    pub fn spawn<B: Bundle>(&mut self, bundle: B) {
        self.buf.spawn(bundle.into_parts());
    }

    /// Records a spawn under an id from `Entities::reserve`.
    pub fn spawn_reserved<B: Bundle>(&mut self, id: EntityId, bundle: B) {
        self.buf.insert(id.to_backend(), bundle.into_parts());
    }

    /// Records a despawn.
    pub fn despawn(&mut self, id: EntityId) {
        self.buf.despawn(id.to_backend());
    }

    /// Records adding (or overwriting) one component.
    pub fn insert<C: Component>(&mut self, id: EntityId, component: C) {
        self.buf.insert_one(id.to_backend(), component);
    }

    /// Records removing one component; applying it to an entity without it is a no-op.
    pub fn remove<C: Component>(&mut self, id: EntityId) {
        self.buf.remove_one::<C>(id.to_backend());
    }

    /// Records adding a tag.
    pub fn add_tag<T: Tag>(&mut self, id: EntityId) {
        self.buf.insert_one(id.to_backend(), T::default());
    }

    /// Records removing a tag.
    pub fn remove_tag<T: Tag>(&mut self, id: EntityId) {
        self.buf.remove_one::<T>(id.to_backend());
    }
}

/// Events sent during one phase and readable during the next: `send` goes to the back, `advance` at a phase
/// boundary makes it the front.
#[derive(Default)]
pub struct EventQueue<E> {
    front: Vec<E>,
    back: Vec<E>,
}

impl<E> EventQueue<E> {
    /// An empty queue.
    pub fn new() -> Self {
        Self {
            front: Vec::new(),
            back: Vec::new(),
        }
    }

    /// Queues an event for the next phase.
    pub fn send(&mut self, event: E) {
        self.back.push(event);
    }

    /// Events sent before the last `advance`.
    pub fn iter(&self) -> std::slice::Iter<'_, E> {
        self.front.iter()
    }

    /// Drops the old front and promotes the back.
    pub fn advance(&mut self) {
        self.front.clear();
        std::mem::swap(&mut self.front, &mut self.back);
    }
}

/// Entities whose replicated state changed since the last send. One set per entity kind. Marking is O(1) and
/// does not move the entity between layouts.
#[derive(Default)]
pub struct DirtySet {
    generation_by_slot: Vec<u32>,
    list: Vec<EntityId>,
}

impl DirtySet {
    /// An empty set.
    pub fn new() -> Self {
        Self::default()
    }

    /// Marks an entity; marking twice in one window lists it once.
    pub fn mark(&mut self, id: EntityId) {
        let (slot, generation) = id.slot_and_generation();
        if slot >= self.generation_by_slot.len() {
            self.generation_by_slot.resize(slot + 1, 0);
        }
        if self.generation_by_slot[slot] != generation {
            self.generation_by_slot[slot] = generation;
            self.list.push(id);
        }
    }

    /// Takes the marked entities that are still alive and clears the set. A reused slot is not confused
    /// with its previous occupant because the stored generation differs.
    pub fn take_live(&mut self, entities: &Entities) -> Vec<EntityId> {
        let mut out = std::mem::take(&mut self.list);
        for id in &out {
            self.generation_by_slot[id.slot_and_generation().0] = 0;
        }
        out.retain(|id| entities.contains(*id));
        out
    }

    /// Number of listed entities, including ones despawned since.
    pub fn len(&self) -> usize {
        self.list.len()
    }

    /// True when nothing is marked.
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }
}

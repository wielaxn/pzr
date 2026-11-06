//! Rust port of eldritch engine (C++) by its author, Apache-2.0. Throwaway spike, not the core.
//!
//! The world a system runs against: the store, typed resources, handoff slots, and a few plain cells for
//! synthetic systems. Everything reachable through `&World` is safe to share between systems that the plan
//! does not order.

use std::any::{Any, TypeId};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};

use super::bitset::BitSet;
use super::exec::Executor;
use crate::store::{ComponentId, Store, TypeIdMap};

/// Something a world keeps one of.
pub trait Resource: Send + Sync + 'static {}
impl<T: Send + Sync + 'static> Resource for T {}

/// A value one system returns and others take as input, alive until the end of the tick.
pub trait Handoff: Default + Send + Sync + 'static {
	fn clear(&mut self);
	fn is_empty(&self) -> bool;
}

impl<T: Send + Sync + 'static> Handoff for Vec<T> {
	fn clear(&mut self) {
		Vec::clear(self);
	}
	fn is_empty(&self) -> bool {
		Vec::is_empty(self)
	}
}

/// The slot of one handoff type.
pub(crate) trait AnySlot: Send + Sync {
	fn clear(&self);
	fn is_empty(&self) -> bool;
}

impl<T: Handoff> AnySlot for RwLock<T> {
	fn clear(&self) {
		self.write().expect("slot").clear();
	}
	fn is_empty(&self) -> bool {
		self.read().expect("slot").is_empty()
	}
}

/// Marker that gives a slot a channel id different from a resource of the same type.
pub(crate) struct SlotKey<T>(std::marker::PhantomData<T>);

/// The world.
pub struct World {
	pub store: Store,
	channels: TypeIdMap<u32>,
	next_channel: u32,
	resources: TypeIdMap<Arc<dyn Any + Send + Sync>>,
	slots: Vec<Arc<dyn AnySlot>>,
	slot_by_type: TypeIdMap<Arc<dyn Any + Send + Sync>>,
	/// Plain cells for synthetic systems and state hashes: components first, then channels.
	pub cells: Vec<AtomicU64>,
	/// Components of which an entity has exactly one (the kind tags): queries with different kinds are disjoint.
	pub kinds: BitSet,
	pub tick: u64,
	exec: RwLock<Arc<dyn Executor>>,
}

impl Default for World {
	fn default() -> Self {
		Self::new()
	}
}

impl World {
	pub fn new() -> Self {
		Self {
			store: Store::new(),
			channels: TypeIdMap::default(),
			next_channel: 0,
			resources: TypeIdMap::default(),
			slots: Vec::new(),
			slot_by_type: TypeIdMap::default(),
			cells: Vec::new(),
			kinds: BitSet::default(),
			tick: 0,
			exec: RwLock::new(Arc::new(super::exec::Serial)),
		}
	}

	/// Declares `T` one of the exclusive kind components.
	pub fn declare_kind<T: crate::store::Component>(&mut self) {
		let id: ComponentId = self.store.registry_mut().register::<T>();
		self.kinds.insert(id.0);
	}

	pub fn channel_id_of(&mut self, type_id: TypeId) -> u32 {
		if let Some(&id) = self.channels.get(&type_id) {
			return id;
		}
		let id = self.next_channel;
		self.next_channel += 1;
		self.channels.insert(type_id, id);
		id
	}

	/// Number of channels (resources and slots) seen so far.
	pub fn channel_count(&self) -> u32 {
		self.next_channel
	}

	/// Reserves `n` channel ids for synthetic systems, returning the first.
	pub fn reserve_channels(&mut self, n: u32) -> u32 {
		let first = self.next_channel;
		self.next_channel += n;
		first
	}

	pub fn insert_resource<T: Resource>(&mut self, value: T) {
		self.resources
			.insert(TypeId::of::<T>(), Arc::new(RwLock::new(value)));
	}

	pub(crate) fn resource_handle<T: Resource>(&self) -> Option<Arc<RwLock<T>>> {
		self.resources
			.get(&TypeId::of::<T>())
			.and_then(|a| Arc::clone(a).downcast::<RwLock<T>>().ok())
	}

	/// The executor that in-system parallel work (`Query::par_for_each`) runs on.
	pub fn executor(&self) -> Arc<dyn Executor> {
		self.exec.read().expect("executor").clone()
	}

	pub fn set_executor(&self, e: Arc<dyn Executor>) {
		*self.exec.write().expect("executor") = e;
	}

	pub fn has_resource<T: Resource>(&self) -> bool {
		self.resources.contains_key(&TypeId::of::<T>())
	}

	/// The slot of `T`, created on first use.
	pub(crate) fn slot_handle<T: Handoff>(&mut self) -> Arc<RwLock<T>> {
		let key = TypeId::of::<T>();
		if let Some(a) = self.slot_by_type.get(&key) {
			return Arc::clone(a).downcast::<RwLock<T>>().expect("slot type");
		}
		let slot = Arc::new(RwLock::new(T::default()));
		self.slots.push(slot.clone());
		self.slot_by_type.insert(key, slot.clone());
		slot
	}

	/// Empties every slot: the end of the tick.
	pub fn clear_slots(&self) {
		for s in &self.slots {
			s.clear();
		}
	}

	pub fn slot_count(&self) -> usize {
		self.slots.len()
	}

	/// Sizes the synthetic cells.
	pub fn init_cells(&mut self, n: usize) {
		self.cells = (0..n)
			.map(|i| AtomicU64::new(0x9E37_79B9_7F4A_7C15 ^ i as u64))
			.collect();
	}

	/// Order-sensitive mix of all synthetic cells.
	pub fn cells_hash(&self) -> u64 {
		self.cells.iter().fold(0xCBF2_9CE4_8422_2325u64, |h, c| {
			(h ^ c.load(Ordering::Relaxed)).wrapping_mul(0x100_0000_01B3)
		})
	}
}

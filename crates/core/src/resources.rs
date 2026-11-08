//! Partial Rust port of the author's own engine (C++).
//!
//! The values systems share besides the entities: resources (one value per type, behind a lock) and the
//! handoff slots (one value per type that a system returns and others take, emptied at the end of the tick),
//! and the dense ids the planner works with. Nothing here records events or changes.

use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::marker::PhantomData;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};

/// Something an app keeps one of.
pub trait Resource: Send + Sync + 'static {}
impl<T: Send + Sync + 'static> Resource for T {}

/// A value one system returns and others take as `In`, alive until the end of the tick.
pub trait Handoff: Default + Send + Sync + 'static {
	/// Empties the value (the end of the tick, and before an `Out` is filled).
	fn clear(&mut self);

	/// True when the value holds nothing. A consumer registered with `skip_if_empty` is skipped in a tick where every
	/// handoff it takes is empty, and a returned value that says it is empty is not even stored. The default says
	/// "never empty", which is always safe: such a handoff is never skipped on.
	fn is_empty(&self) -> bool {
		false
	}
}

impl<T: Send + Sync + 'static> Handoff for Vec<T> {
	fn clear(&mut self) {
		Vec::clear(self);
	}

	fn is_empty(&self) -> bool {
		Vec::is_empty(self)
	}
}

/// A handoff slot: the value behind a lock, and a flag that says whether it may hold something this tick. The
/// producer sets the flag when it leaves a value that is not empty; the consumers that may be skipped read the flag
/// instead of taking the lock, and the end of the tick locks and clears only the slots whose flag is set.
pub struct Slot<T> {
	value: RwLock<T>,
	filled: AtomicBool,
	/// Shared by all the slots of an app: set when any of them is filled, so a tick in which nothing was handed off
	/// clears nothing.
	any_filled: Arc<AtomicBool>,
}

impl<T: Handoff> Slot<T> {
	fn new(any_filled: Arc<AtomicBool>) -> Self {
		Self {
			value: RwLock::new(T::default()),
			filled: AtomicBool::new(false),
			any_filled,
		}
	}

	fn mark_filled(&self) {
		self.filled.store(true, Ordering::Release);
		if !self.any_filled.load(Ordering::Relaxed) {
			self.any_filled.store(true, Ordering::Release);
		}
	}

	pub(crate) fn is_filled(&self) -> bool {
		self.filled.load(Ordering::Acquire)
	}

	pub(crate) fn read(&self) -> RwLockReadGuard<'_, T> {
		self.value.read().expect("slot")
	}

	/// The cleared value to fill in place; the flag is set when the guard is dropped holding something.
	pub(crate) fn write_cleared(&self) -> Filling<'_, T> {
		let mut guard = self.value.write().expect("slot");
		guard.clear();
		Filling {
			guard,
			slot: self,
		}
	}

	/// Stores a returned value. An empty one is not stored: the slot is empty already.
	pub(crate) fn put(
		&self,
		value: T,
	) {
		if value.is_empty() {
			return;
		}
		*self.value.write().expect("slot") = value;
		self.mark_filled();
	}
}

/// The write guard of a slot being filled by its producer.
pub struct Filling<'a, T: Handoff> {
	guard: RwLockWriteGuard<'a, T>,
	slot: &'a Slot<T>,
}

impl<T: Handoff> std::ops::Deref for Filling<'_, T> {
	type Target = T;

	fn deref(&self) -> &T {
		&self.guard
	}
}

impl<T: Handoff> std::ops::DerefMut for Filling<'_, T> {
	fn deref_mut(&mut self) -> &mut T {
		&mut self.guard
	}
}

impl<T: Handoff> Drop for Filling<'_, T> {
	fn drop(&mut self) {
		if self.guard.is_empty() {
			self.slot.filled.store(false, Ordering::Release);
		} else {
			self.slot.mark_filled();
		}
	}
}

pub(crate) trait AnySlot: Send + Sync {
	/// Empties the value if the producer left something (the end of the tick).
	fn clear(&self);

	/// True when the producer left a value that is not empty this tick.
	fn is_filled(&self) -> bool;
}

impl<T: Handoff> AnySlot for Slot<T> {
	fn clear(&self) {
		if self.filled.load(Ordering::Acquire) {
			self.filled.store(false, Ordering::Release);
			self.value.write().expect("slot").clear();
		}
	}

	fn is_filled(&self) -> bool {
		self.filled.load(Ordering::Acquire)
	}
}

// pzr:opt D046 resource lookups hash a TypeId with one multiplication, and slots carry a flag so the end of a tick clears only what was filled (sim-determinism, scheduler tests)
/// A hasher for the keys that are `TypeId`s: they are hashes already, so one multiplication is enough, where the
/// default hasher costs more than the rest of a resource lookup.
#[derive(Default)]
pub(crate) struct TypeIdHasher(u64);

const HASH_MULTIPLIER: u64 = 0x9E37_79B9_7F4A_7C15;

impl Hasher for TypeIdHasher {
	fn finish(&self) -> u64 {
		self.0
	}

	fn write(
		&mut self,
		bytes: &[u8],
	) {
		for &byte in bytes {
			self.write_u64(u64::from(byte));
		}
	}

	fn write_u64(
		&mut self,
		value: u64,
	) {
		self.0 = (self.0.rotate_left(5) ^ value).wrapping_mul(HASH_MULTIPLIER);
	}
}

/// A map keyed by type, with the cheap hasher.
type TypeMap<V> = HashMap<TypeId, V, BuildHasherDefault<TypeIdHasher>>;

/// Marker that gives a handoff slot a channel id different from a resource of the same type.
pub(crate) struct SlotKey<T>(PhantomData<T>);

/// The resources and handoff slots of an app.
#[derive(Default)]
pub struct Resources {
	values: TypeMap<Box<dyn Any + Send + Sync>>,
	slots: TypeMap<Box<dyn Any + Send + Sync>>,
	slot_list: Vec<(TypeId, Arc<dyn AnySlot>)>,
	any_filled: Arc<AtomicBool>,
	/// Optional resources that a system found missing when it was registered: (system, resource type, its name).
	missed: Vec<(String, TypeId, &'static str)>,
}

impl Resources {
	pub fn new() -> Self {
		Self::default()
	}

	/// Stores `value`, replacing a value of the same type.
	pub fn insert<T: Resource>(
		&mut self,
		value: T,
	) {
		let handle = Arc::new(RwLock::new(value));
		self.values.insert(TypeId::of::<T>(), Box::new(handle));
	}

	pub fn contains<T: Resource>(&self) -> bool {
		self.values.contains_key(&TypeId::of::<T>())
	}

	pub fn read<T: Resource>(&self) -> Option<RwLockReadGuard<'_, T>> {
		self.handle_ref::<T>().map(|lock| lock.read().expect("resource lock"))
	}

	pub fn write<T: Resource>(&self) -> Option<RwLockWriteGuard<'_, T>> {
		self.handle_ref::<T>().map(|lock| lock.write().expect("resource lock"))
	}

	fn handle_ref<T: Resource>(&self) -> Option<&Arc<RwLock<T>>> {
		self.values.get(&TypeId::of::<T>()).and_then(|b| b.downcast_ref::<Arc<RwLock<T>>>())
	}

	/// The handoff `T` of this tick, for an exclusive system registered with `takes::<T>()`; `None` when nothing
	/// asked for the slot.
	pub fn handoff<T: Handoff>(&self) -> Option<RwLockReadGuard<'_, T>> {
		let slot = self.slots.get(&TypeId::of::<T>())?.downcast_ref::<Arc<Slot<T>>>()?;
		Some(slot.read())
	}

	/// Remembers that `system` was registered while `T` was missing, so `finish` can tell when `T` turns up after all.
	pub(crate) fn note_missed<T: Resource>(
		&mut self,
		system: &str,
	) {
		self.missed.push((system.to_owned(), TypeId::of::<T>(), std::any::type_name::<T>()));
	}

	/// The first optional resource that a system registered without, although the app has it now: (system, resource).
	pub(crate) fn first_inserted_too_late(&self) -> Option<(String, &'static str)> {
		self.missed
			.iter()
			.find(|(_, type_id, _)| self.values.contains_key(type_id))
			.map(|(system, _, name)| (system.clone(), *name))
	}

	pub(crate) fn handle<T: Resource>(&self) -> Option<Arc<RwLock<T>>> {
		self.handle_ref::<T>().cloned()
	}

	/// The slot of `T`, created on first use.
	pub(crate) fn slot<T: Handoff>(&mut self) -> Arc<Slot<T>> {
		let key = TypeId::of::<T>();
		if let Some(existing) = self.slots.get(&key).and_then(|b| b.downcast_ref::<Arc<Slot<T>>>())
		{
			return existing.clone();
		}
		let slot = Arc::new(Slot::new(self.any_filled.clone()));
		self.slot_list.push((key, slot.clone()));
		self.slots.insert(key, Box::new(slot.clone()));
		slot
	}

	/// The slot of the handoff type `type_id`, without its type: what a consumer that may be skipped looks at.
	pub(crate) fn slot_of(
		&self,
		type_id: TypeId,
	) -> Option<Arc<dyn AnySlot>> {
		self.slot_list.iter().find(|(key, _)| *key == type_id).map(|(_, slot)| slot.clone())
	}

	/// Empties every slot a producer filled: the end of the tick.
	pub(crate) fn clear_slots(&self) {
		if self.any_filled.load(Ordering::Acquire) {
			self.any_filled.store(false, Ordering::Release);
			for (_, slot) in &self.slot_list {
				slot.clear();
			}
		}
	}
}

/// Dense ids for the planner's bit sets: one numbering for component types, one for channels.
#[derive(Default)]
pub struct Ids {
	components: HashMap<TypeId, u32>,
	channels: HashMap<TypeId, u32>,
	handoff_types: HashMap<u32, (TypeId, &'static str)>,
}

impl Ids {
	pub(crate) fn component(
		&mut self,
		type_id: TypeId,
	) -> u32 {
		dense(&mut self.components, type_id)
	}

	pub(crate) fn channel(
		&mut self,
		type_id: TypeId,
	) -> u32 {
		dense(&mut self.channels, type_id)
	}

	/// The channel of the handoff slot of `T`, remembering the type for the counters.
	pub(crate) fn handoff_channel<T: Handoff>(&mut self) -> u32 {
		let channel = self.channel(TypeId::of::<SlotKey<T>>());
		self.handoff_types.insert(channel, (TypeId::of::<T>(), std::any::type_name::<T>()));
		channel
	}

	pub(crate) fn handoff_name(
		&self,
		channel: u32,
	) -> &'static str {
		self.handoff_types.get(&channel).map_or("?", |&(_, name)| name)
	}

	pub(crate) fn handoff_type(
		&self,
		channel: u32,
	) -> Option<TypeId> {
		self.handoff_types.get(&channel).map(|&(id, _)| id)
	}
}

fn dense(
	map: &mut HashMap<TypeId, u32>,
	type_id: TypeId,
) -> u32 {
	let next = map.len() as u32;
	*map.entry(type_id).or_insert(next)
}

/// Takes the read lock of a resource for a system. A debug build takes it without waiting and panics when a writer holds it: the plan
/// never runs two conflicting systems at once, so a held lock means a system touches a resource its parameters did not declare.
pub(crate) fn lock_read<T>(lock: &RwLock<T>) -> RwLockReadGuard<'_, T> {
	#[cfg(debug_assertions)]
	{
		lock.try_read().unwrap_or_else(|_| held_elsewhere::<T>())
	}
	#[cfg(not(debug_assertions))]
	{
		lock.read().expect("resource lock")
	}
}

/// Takes the write lock of a resource for a system; see [`lock_read`].
pub(crate) fn lock_write<T>(lock: &RwLock<T>) -> RwLockWriteGuard<'_, T> {
	#[cfg(debug_assertions)]
	{
		lock.try_write().unwrap_or_else(|_| held_elsewhere::<T>())
	}
	#[cfg(not(debug_assertions))]
	{
		lock.write().expect("resource lock")
	}
}

#[cfg(debug_assertions)]
fn held_elsewhere<T>() -> ! {
	panic!(
		"resource {} is locked by another system or a poisoned lock: two systems that conflict on it ran at once, \
		 so one of them reaches the resource without declaring it",
		std::any::type_name::<T>()
	)
}

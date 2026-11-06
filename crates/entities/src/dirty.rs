//! Change tracking for replication: which entities changed since the last send.
//!
//! The component store reports no changes by itself, so code that changes a replicated value marks the entity
//! here. There is one [`DirtySet`] per kind ([`DirtySets`]). A mark costs a few nanoseconds and moves nothing
//! between storage layouts; a marker component added and removed through commands measured about 50 times
//! worse ([entity-store spike](../../../docs/plans/spikes/entity-store.md), table g).
//!
//! Parallel phases must not share a set. Each worker marks into its own [`WorkerMarks`], and the join step merges
//! them in worker order into the sets, so the result does not depend on thread timing.

use crate::handle::Handle;
use crate::kind::{EntityKind, PerKind};
use crate::store::Entities;

/// The entities of one kind whose state changed since the last send.
#[derive(Debug, Default)]
pub struct DirtySet {
	/// For each handle slot, the newest generation marked since the last drain; 0 when none is.
	newest_generation_by_slot: Vec<u32>,
	marked: Vec<Handle>,
}

impl DirtySet {
	/// An empty set.
	pub fn new() -> Self {
		Self::default()
	}

	/// Marks an entity. Marking the same entity again before the next drain changes nothing. A mark for an
	/// older occupant of a slot than one already marked is ignored: that occupant is certainly gone. A mark
	/// stays right when the entity migrates to another shard, because a handle does not name a shard.
	pub fn mark(&mut self, handle: Handle) {
		let slot = handle.slot() as usize;
		if slot >= self.newest_generation_by_slot.len() {
			self.newest_generation_by_slot.resize(slot + 1, 0);
		}
		if self.newest_generation_by_slot[slot] >= handle.generation() {
			return;
		}
		self.newest_generation_by_slot[slot] = handle.generation();
		self.marked.push(handle);
	}

	/// How many marks are waiting, including entities despawned since they were marked.
	pub fn len(&self) -> usize {
		self.marked.len()
	}

	/// True when nothing is marked.
	pub fn is_empty(&self) -> bool {
		self.marked.is_empty()
	}

	/// Takes the marked entities that are still alive, in the order they were first marked, and empties the set.
	/// Entities despawned since they were marked are dropped, even when a new entity now uses their slot.
	pub fn take_live(&mut self, entities: &Entities) -> Vec<Handle> {
		let mut taken = std::mem::take(&mut self.marked);
		for handle in &taken {
			self.newest_generation_by_slot[handle.slot() as usize] = 0;
		}
		taken.retain(|handle| entities.is_alive(*handle));
		taken
	}
}

/// The marks one worker of a parallel phase has collected. Cheap to fill, and not shared with other workers.
#[derive(Debug, Default)]
pub struct WorkerMarks {
	marked: Vec<Handle>,
}

impl WorkerMarks {
	/// An empty list.
	pub fn new() -> Self {
		Self::default()
	}

	/// Marks an entity. Repeats are fine; the sets remove them when the lists are merged.
	pub fn mark(&mut self, handle: Handle) {
		self.marked.push(handle);
	}

	/// How many marks the worker has collected.
	pub fn len(&self) -> usize {
		self.marked.len()
	}

	/// True when the worker marked nothing.
	pub fn is_empty(&self) -> bool {
		self.marked.is_empty()
	}
}

/// One [`DirtySet`] for each kind of entity.
#[derive(Debug, Default)]
pub struct DirtySets {
	sets: PerKind<DirtySet>,
}

impl DirtySets {
	/// Empty sets for every kind.
	pub fn new() -> Self {
		Self::default()
	}

	/// Marks an entity in the set of its kind.
	pub fn mark(&mut self, handle: Handle) {
		self.sets[handle.kind()].mark(handle);
	}

	/// The set of one kind.
	pub fn of_kind(&mut self, kind: EntityKind) -> &mut DirtySet {
		&mut self.sets[kind]
	}

	/// The join step of a parallel phase: moves every worker's marks into the sets, worker by worker in slice
	/// order and each worker's marks in the order made, and empties the workers' lists. If the work was split
	/// by a fixed rule, the outcome is the same on every run.
	pub fn merge_worker_marks(&mut self, workers: &mut [WorkerMarks]) {
		for worker in workers {
			for handle in worker.marked.drain(..) {
				self.mark(handle);
			}
		}
	}

	/// Takes the live marked entities of one kind. See [`DirtySet::take_live`].
	pub fn take_live(&mut self, kind: EntityKind, entities: &Entities) -> Vec<Handle> {
		self.sets[kind].take_live(entities)
	}
}

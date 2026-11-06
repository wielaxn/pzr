//! Rust port of eldritch engine (C++) by its author, Apache-2.0. Throwaway spike, not the core.
//!
//! Deferred structural changes: typed operations recorded in order, with their payloads in one arena,
//! applied to the store at a boundary. An operation on an entity that is gone by then is dropped.

use std::any::TypeId;

use super::Store;
use super::bundle::Bundle;
use super::entity::Entity;
use super::registry::{Component, TypeInfo};

type ApplyFn = unsafe fn(*mut u8, &mut Store, Entity);
type DropFn = unsafe fn(*mut u8);

struct Op {
	entity: Option<Entity>,
	offset: u32,
	apply: ApplyFn,
	drop: Option<DropFn>,
}

const ARENA_ALIGN: usize = 16;

/// A list of recorded changes. `Send`, so a system's buffer can cross threads.
#[derive(Default)]
pub struct CommandBuffer {
	ops: Vec<Op>,
	// Words of 16 bytes, so every payload up to 16-byte alignment sits at a correctly aligned offset.
	arena: Vec<u128>,
}

unsafe fn apply_spawn<B: Bundle>(p: *mut u8, store: &mut Store, e: Entity) {
	// Safety: `p` points at a `B` written by `spawn`; it is read out exactly once.
	let bundle = unsafe { p.cast::<B>().read() };
	store.spawn_at(e, bundle);
}

unsafe fn apply_spawn_fresh<B: Bundle>(p: *mut u8, store: &mut Store, _e: Entity) {
	// Safety: as `apply_spawn`.
	let bundle = unsafe { p.cast::<B>().read() };
	store.spawn(bundle);
}

unsafe fn apply_insert<C: Component>(p: *mut u8, store: &mut Store, e: Entity) {
	// Safety: `p` points at a `C` written by `insert`; `insert_erased` moves it out or drops it.
	unsafe { store.insert_erased(e, TypeInfo::of::<C>(), p) };
}

unsafe fn apply_despawn(_p: *mut u8, store: &mut Store, e: Entity) {
	store.despawn(e);
}

unsafe fn apply_remove<C: Component>(_p: *mut u8, store: &mut Store, e: Entity) {
	store.remove_dyn(e, TypeId::of::<C>());
}

unsafe fn apply_mark<C: Component>(_p: *mut u8, store: &mut Store, e: Entity) {
	store.mark_mutated::<C>(e);
}

unsafe fn drop_payload<T>(p: *mut u8) {
	// Safety: `p` points at a live `T` written by the buffer and never applied.
	unsafe { std::ptr::drop_in_place(p.cast::<T>()) }
}

impl CommandBuffer {
	pub fn new() -> Self {
		Self::default()
	}

	pub fn is_empty(&self) -> bool {
		self.ops.is_empty()
	}

	pub fn len(&self) -> usize {
		self.ops.len()
	}

	fn push_payload<T: Send>(&mut self, value: T) -> u32 {
		assert!(
			std::mem::align_of::<T>() <= ARENA_ALIGN,
			"payload alignment above 16"
		);
		let words = std::mem::size_of::<T>().div_ceil(ARENA_ALIGN);
		let offset = self.arena.len() * ARENA_ALIGN;
		self.arena.resize(self.arena.len() + words, 0);
		if words > 0 {
			// Safety: the arena has room for `size_of::<T>()` bytes at `offset`, aligned to 16.
			unsafe {
				self.arena
					.as_mut_ptr()
					.cast::<u8>()
					.add(offset)
					.cast::<T>()
					.write(value)
			};
		}
		offset as u32
	}

	/// Records a spawn; the entity gets its id when the buffer is applied.
	pub fn spawn<B: Bundle>(&mut self, bundle: B) {
		let offset = self.push_payload(bundle);
		self.ops.push(Op {
			entity: None,
			offset,
			apply: apply_spawn_fresh::<B>,
			drop: Some(drop_payload::<B>),
		});
	}

	/// Records a spawn under a handle from `Store::reserve_entity`.
	pub fn spawn_reserved<B: Bundle>(&mut self, e: Entity, bundle: B) {
		let offset = self.push_payload(bundle);
		self.ops.push(Op {
			entity: Some(e),
			offset,
			apply: apply_spawn::<B>,
			drop: Some(drop_payload::<B>),
		});
	}

	pub fn despawn(&mut self, e: Entity) {
		self.ops.push(Op {
			entity: Some(e),
			offset: 0,
			apply: apply_despawn,
			drop: None,
		});
	}

	/// Records adding a component, or overwriting it.
	pub fn insert<C: Component>(&mut self, e: Entity, value: C) {
		let offset = self.push_payload(value);
		self.ops.push(Op {
			entity: Some(e),
			offset,
			apply: apply_insert::<C>,
			drop: Some(drop_payload::<C>),
		});
	}

	/// Records removing a component; a no-op when it is not there at apply time.
	pub fn remove<C: Component>(&mut self, e: Entity) {
		self.ops.push(Op {
			entity: Some(e),
			offset: 0,
			apply: apply_remove::<C>,
			drop: None,
		});
	}

	pub fn mark_mutated<C: Component>(&mut self, e: Entity) {
		self.ops.push(Op {
			entity: Some(e),
			offset: 0,
			apply: apply_mark::<C>,
			drop: None,
		});
	}

	/// Applies the recorded changes in order and empties the buffer (keeping its capacity).
	pub fn apply(&mut self, store: &mut Store) {
		let ops = std::mem::take(&mut self.ops);
		let base = self.arena.as_mut_ptr().cast::<u8>();
		for op in &ops {
			// Safety: each op's payload was written by the matching recorder and is consumed once here.
			// A panic in `apply` leaks the rest of the payloads, which is safe.
			unsafe {
				(op.apply)(
					base.add(op.offset as usize),
					store,
					op.entity.unwrap_or_else(placeholder),
				)
			};
		}
		self.arena.clear();
		self.ops = ops;
		self.ops.clear();
	}
}

fn placeholder() -> Entity {
	Entity::new(0, std::num::NonZeroU32::MIN)
}

impl Drop for CommandBuffer {
	fn drop(&mut self) {
		let base = self.arena.as_mut_ptr().cast::<u8>();
		for op in &self.ops {
			if let Some(d) = op.drop {
				// Safety: an op still in the list was never applied, so its payload is live.
				unsafe { d(base.add(op.offset as usize)) };
			}
		}
	}
}

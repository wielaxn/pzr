//! Rust port of eldritch engine (C++) by its author, Apache-2.0. Throwaway spike, not the core.
//!
//! The archetype store: entities with generations, archetypes of paged columns, structural changes
//! (spawn, despawn, insert, remove), change masks, queries and a deferred command buffer.
//!
//! # Safety argument (spec: ecs.md 8.2)
//!
//! All `unsafe` in the spike is in this module and its children. The safe API cannot cause undefined
//! behaviour because:
//! 1. A column cell is reached only through (a) `&mut Store` (exclusive, so no other reference exists),
//!    or (b) a shared `&Store` with a checked per-column flag (`Ref`, `QueryBorrow`): many readers or one
//!    writer, acquired with atomics before any pointer is formed and released on drop.
//! 2. A reference or chunk borrowed from a store has the lifetime of the `&Store` (or of the borrow
//!    object) it came from, and every structural change needs `&mut Store`, so no pointer outlives the
//!    page it points into.
//! 3. Within one query, a row is visited once, and chunks of one query cover disjoint row ranges, so two
//!    `&mut` items never alias.
//! 4. Values are moved bytewise exactly once: a source cell is either forgotten (moved), dropped in place,
//!    or read out, never two of them; pages free only rows already vacated.
//! 5. `Store` is `Send + Sync` (through `Page`, which carries the one proof) because every component is
//!    `Send + Sync` and the only `&self` paths that write are the entity reservation (atomics) and the
//!    column flags (atomics).

#![allow(unsafe_code)]

mod archetype;
mod bundle;
mod commands;
mod entity;
mod query;
mod registry;

use std::any::TypeId;
use std::collections::HashMap;
use std::sync::atomic::{AtomicIsize, Ordering};

pub use archetype::REACTIVITY_INDEXES;
pub use bundle::Bundle;
pub use commands::CommandBuffer;
pub use entity::Entity;
pub use query::{
	Added, Batches, BorrowError, Chunk, ChunkIter, Cond, Fetch, Has, Iter, Mutated, Need, Or,
	QueryAccess, QueryBorrow, QueryData, QueryFilter, QueryState, RawPtr, Removed, With, Without,
};
pub use registry::{Component, ComponentId, FastMap, Registry, TypeIdMap, TypeInfo};

use archetype::Archetype;
use entity::{Entities, Location};

struct Edge {
	target: u32,
	/// (column in the source, column in the target) of the components both have.
	copies: Box<[(usize, usize)]>,
}

struct BundleSlot {
	archetype: u32,
	cols: Box<[u32]>,
}

/// The entities and their components.
pub struct Store {
	registry: Registry,
	archetypes: Vec<Archetype>,
	by_set: HashMap<Box<[ComponentId]>, u32>,
	edges: Vec<Edge>,
	bundles: TypeIdMap<BundleSlot>,
	entities: Entities,
	/// `[reader][component][entity index]` = generation of the entity when the component was removed.
	removed: [Vec<Vec<u32>>; REACTIVITY_INDEXES],
	removed_touched: [Vec<u32>; REACTIVITY_INDEXES],
}

impl Default for Store {
	fn default() -> Self {
		Self::new()
	}
}

fn two_mut<T>(v: &mut [T], a: usize, b: usize) -> (&mut T, &mut T) {
	assert_ne!(a, b);
	if a < b {
		let (l, r) = v.split_at_mut(b);
		(&mut l[a], &mut r[0])
	} else {
		let (l, r) = v.split_at_mut(a);
		(&mut r[0], &mut l[b])
	}
}

/// Takes a shared hold on a column flag; false if a writer has it.
pub(crate) fn try_read_lock(flag: &AtomicIsize) -> bool {
	let mut n = flag.load(Ordering::Relaxed);
	loop {
		if n < 0 {
			return false;
		}
		match flag.compare_exchange_weak(n, n + 1, Ordering::Acquire, Ordering::Relaxed) {
			Ok(_) => return true,
			Err(now) => n = now,
		}
	}
}

/// A shared read of one component; holds the column flag until dropped.
pub struct Ref<'a, T> {
	value: &'a T,
	flag: &'a AtomicIsize,
}

impl<T> std::ops::Deref for Ref<'_, T> {
	type Target = T;
	fn deref(&self) -> &T {
		self.value
	}
}

impl<T> Drop for Ref<'_, T> {
	fn drop(&mut self) {
		self.flag.fetch_sub(1, Ordering::Release);
	}
}

impl Store {
	pub fn new() -> Self {
		let mut s = Self {
			registry: Registry::default(),
			archetypes: Vec::new(),
			by_set: HashMap::new(),
			edges: Vec::new(),
			bundles: TypeIdMap::default(),
			entities: Entities::new(),
			removed: Default::default(),
			removed_touched: Default::default(),
		};
		s.find_or_create_archetype(Vec::new());
		s
	}

	pub fn len(&self) -> u32 {
		self.entities.len()
	}

	pub fn is_empty(&self) -> bool {
		self.entities.len() == 0
	}

	pub fn contains(&self, e: Entity) -> bool {
		self.entities.locate(e).is_some()
	}

	pub fn registry(&self) -> &Registry {
		&self.registry
	}

	pub fn registry_mut(&mut self) -> &mut Registry {
		&mut self.registry
	}

	pub(crate) fn archetypes(&self) -> &[Archetype] {
		&self.archetypes
	}

	/// Archetypes in use (grows with distinct component sets, e.g. tag combinations).
	pub fn layouts(&self) -> usize {
		self.archetypes.iter().filter(|a| a.len > 0).count()
	}

	/// The component types of an entity, by name, sorted by registration.
	pub fn component_names(&self, e: Entity) -> Option<Vec<&'static str>> {
		let loc = self.entities.locate(e)?;
		let a = &self.archetypes[loc.archetype as usize];
		Some(
			a.comps
				.iter()
				.map(|&c| self.registry.info(c).name)
				.collect(),
		)
	}

	/// A handle now for an entity that `spawn_at` will create later.
	pub fn reserve_entity(&self) -> Entity {
		self.entities.reserve()
	}

	// --- archetypes ---

	fn find_or_create_archetype(&mut self, comps: Vec<ComponentId>) -> u32 {
		if let Some(&id) = self.by_set.get(comps.as_slice()) {
			return id;
		}
		let id = self.archetypes.len() as u32;
		self.by_set.insert(comps.clone().into_boxed_slice(), id);
		self.archetypes
			.push(Archetype::new(id, comps, &self.registry));
		id
	}

	fn edge(&mut self, from: u32, comp: ComponentId, add: bool) -> usize {
		let a = &self.archetypes[from as usize];
		let known = if add {
			a.add_edges.get(&comp.0)
		} else {
			a.remove_edges.get(&comp.0)
		};
		if let Some(&i) = known {
			return i;
		}
		let mut comps = a.comps.to_vec();
		if add {
			let at = comps
				.binary_search(&comp)
				.expect_err("component already present");
			comps.insert(at, comp);
		} else {
			let at = comps.binary_search(&comp).expect("component missing");
			comps.remove(at);
		}
		let target = self.find_or_create_archetype(comps);
		let (src, dst) = (
			&self.archetypes[from as usize],
			&self.archetypes[target as usize],
		);
		let copies = src
			.comps
			.iter()
			.enumerate()
			.filter_map(|(sc, c)| dst.col(*c).map(|dc| (sc, dc)))
			.collect();
		let i = self.edges.len();
		self.edges.push(Edge { target, copies });
		let a = &mut self.archetypes[from as usize];
		if add {
			a.add_edges.insert(comp.0, i)
		} else {
			a.remove_edges.insert(comp.0, i)
		};
		i
	}

	fn bundle_slot<B: Bundle>(&mut self) -> &BundleSlot {
		let tid = TypeId::of::<B>();
		if !self.bundles.contains_key(&tid) {
			let infos = B::infos();
			let ids: Vec<_> = infos
				.iter()
				.map(|i| self.registry.register_info(*i))
				.collect();
			let mut sorted = ids.clone();
			sorted.sort();
			assert!(
				sorted.windows(2).all(|w| w[0] != w[1]),
				"a bundle names the same component twice"
			);
			let archetype = self.find_or_create_archetype(sorted);
			let a = &self.archetypes[archetype as usize];
			let cols = ids
				.iter()
				.map(|&c| a.col(c).expect("column") as u32)
				.collect();
			self.bundles.insert(tid, BundleSlot { archetype, cols });
		}
		&self.bundles[&tid]
	}

	// --- structural changes ---

	/// Creates an entity with the bundle's components.
	pub fn spawn<B: Bundle>(&mut self, bundle: B) -> Entity {
		let e = self.entities.alloc();
		let placed = self.spawn_at(e, bundle);
		debug_assert!(placed);
		e
	}

	/// Creates the entity for a handle from `reserve_entity`. False (and nothing happens) for a stale handle.
	pub fn spawn_at<B: Bundle>(&mut self, e: Entity, bundle: B) -> bool {
		self.entities.flush();
		self.bundle_slot::<B>();
		let slot = &self.bundles[&TypeId::of::<B>()];
		let arch = &mut self.archetypes[slot.archetype as usize];
		let loc = Location {
			archetype: slot.archetype,
			row: arch.len,
		};
		if !self.entities.place(e, loc) {
			return false;
		}
		let row = arch.push_row(e);
		debug_assert_eq!(row, loc.row);
		let cols = &slot.cols;
		bundle.take(|i, src| {
			let col = cols[i] as usize;
			// Safety: `src` points at a live field the bundle moves out; the cell is inside the new row.
			unsafe { std::ptr::copy_nonoverlapping(src, arch.cell(col, row), arch.sizes[col]) };
		});
		arch.mark_row_added(row);
		true
	}

	/// Destroys an entity and its components. False when the handle is stale.
	pub fn despawn(&mut self, e: Entity) -> bool {
		self.entities.flush();
		let Some(loc) = self.entities.locate(e) else {
			return false;
		};
		self.archetypes[loc.archetype as usize].drop_row(loc.row);
		self.swap_remove_forget(loc.archetype, loc.row);
		self.entities.free_entity(e);
		true
	}

	/// Fills the hole at `row` with the archetype's last row. The cells of `row` are already moved or dropped.
	fn swap_remove_forget(&mut self, archetype: u32, row: u32) {
		let a = &mut self.archetypes[archetype as usize];
		let last = a.len - 1;
		if row != last {
			for col in 0..a.comps.len() {
				// Safety: distinct cells (row != last) of the same column, both inside their pages.
				unsafe {
					std::ptr::copy_nonoverlapping(a.cell(col, last), a.cell(col, row), a.sizes[col])
				};
			}
			let moved = a.entity_at(last);
			a.set_entity(row, moved);
			a.copy_row_bits(last, row);
			self.entities
				.set_location(moved.index(), Location { archetype, row });
		}
		a.clear_row_bits(last);
		a.pop_last_row();
	}

	fn note_removed(&mut self, c: ComponentId, e: Entity) {
		let capacity = self.entities.capacity();
		for r in 0..REACTIVITY_INDEXES {
			let table = &mut self.removed[r];
			if table.len() <= c.0 as usize {
				table.resize_with(c.0 as usize + 1, Vec::new);
			}
			let gens = &mut table[c.0 as usize];
			if gens.is_empty() {
				gens.resize(capacity.max(e.index() as usize + 1), 0);
				self.removed_touched[r].push(c.0);
			}
			if gens.len() <= e.index() as usize {
				gens.resize(capacity.max(e.index() as usize + 1), 0);
			}
			gens[e.index() as usize] = e.generation();
		}
	}

	pub(crate) fn removed_generation(
		&self,
		index: usize,
		c: ComponentId,
		entity_index: u32,
	) -> u32 {
		self.removed[index]
			.get(c.0 as usize)
			.and_then(|g| g.get(entity_index as usize))
			.copied()
			.unwrap_or(0)
	}

	/// Adds a component, or overwrites it (and marks it mutated) when the entity has it. False for a stale handle.
	pub fn insert<C: Component>(&mut self, e: Entity, value: C) -> bool {
		let value = std::mem::ManuallyDrop::new(value);
		// Safety: the value is moved out exactly once by `insert_erased`.
		unsafe { self.insert_erased(e, TypeInfo::of::<C>(), (&raw const *value).cast()) }
	}

	/// # Safety
	/// `src` points at a live value described by `info`; it is moved out (copied, or dropped on a stale handle).
	pub(crate) unsafe fn insert_erased(
		&mut self,
		e: Entity,
		info: TypeInfo,
		src: *const u8,
	) -> bool {
		self.entities.flush();
		let Some(loc) = self.entities.locate(e) else {
			if let Some(d) = info.drop {
				// Safety: by the contract; the value is dropped instead of stored.
				unsafe { d(src.cast_mut()) };
			}
			return false;
		};
		let id = self.registry.register_info(info);
		let a = &mut self.archetypes[loc.archetype as usize];
		if let Some(col) = a.col(id) {
			let cell = a.cell(col, loc.row);
			if let Some(d) = info.drop {
				// Safety: the old value is live and is replaced right after.
				unsafe { d(cell) };
			}
			// Safety: the cell is inside the row; `src` is the value to move in.
			unsafe { std::ptr::copy_nonoverlapping(src, cell, info.layout.size()) };
			a.mark_mutated(col, loc.row);
			return true;
		}
		let edge = self.edge(loc.archetype, id, true);
		let (target, row) = self.move_to(e, loc, edge);
		let dst = &mut self.archetypes[target as usize];
		let col = dst.col(id).expect("target has the component");
		// Safety: the new cell is inside the new row; `src` is the value to move in.
		unsafe { std::ptr::copy_nonoverlapping(src, dst.cell(col, row), info.layout.size()) };
		dst.mark_added(col, row);
		self.finish_move(e, loc, target, row);
		true
	}

	/// Pushes a row for `e` in the edge's target and copies the shared columns. The source row is untouched.
	fn move_to(&mut self, e: Entity, loc: Location, edge: usize) -> (u32, u32) {
		let target = self.edges[edge].target;
		let (src, dst) = two_mut(
			&mut self.archetypes,
			loc.archetype as usize,
			target as usize,
		);
		let row = dst.push_row(e);
		for &(sc, dc) in self.edges[edge].copies.iter() {
			// Safety: both cells are inside live rows of different archetypes; the source cell is
			// forgotten by `finish_move`.
			unsafe {
				std::ptr::copy_nonoverlapping(
					src.cell(sc, loc.row),
					dst.cell(dc, row),
					src.sizes[sc],
				)
			};
			dst.copy_bits_from(dc, row, src, sc, loc.row);
		}
		(target, row)
	}

	fn finish_move(&mut self, e: Entity, from: Location, target: u32, row: u32) {
		self.entities.set_location(
			e.index(),
			Location {
				archetype: target,
				row,
			},
		);
		self.swap_remove_forget(from.archetype, from.row);
	}

	/// Removes a component and returns it; `None` when the entity or the component is missing.
	pub fn remove<C: Component>(&mut self, e: Entity) -> Option<C> {
		self.entities.flush();
		let id = self.registry.get::<C>()?;
		let loc = self.entities.locate(e)?;
		let col = self.archetypes[loc.archetype as usize].col(id)?;
		// Safety: the cell holds a live `C`; it is read out once and the row's cell is forgotten by the move.
		let value = unsafe {
			self.archetypes[loc.archetype as usize]
				.cell(col, loc.row)
				.cast::<C>()
				.read()
		};
		self.complete_remove(e, loc, id);
		Some(value)
	}

	/// Removes and drops a component given by type; false when nothing was removed.
	pub fn remove_dyn(&mut self, e: Entity, type_id: TypeId) -> bool {
		self.entities.flush();
		let Some(id) = self.registry.get_by_type(type_id) else {
			return false;
		};
		let Some(loc) = self.entities.locate(e) else {
			return false;
		};
		let a = &self.archetypes[loc.archetype as usize];
		let Some(col) = a.col(id) else { return false };
		if let Some(d) = self.registry.info(id).drop {
			// Safety: the cell holds a live value of this type, dropped once and then forgotten by the move.
			unsafe { d(a.cell(col, loc.row)) };
		}
		self.complete_remove(e, loc, id);
		true
	}

	fn complete_remove(&mut self, e: Entity, loc: Location, id: ComponentId) {
		let edge = self.edge(loc.archetype, id, false);
		let (target, row) = self.move_to(e, loc, edge);
		self.finish_move(e, loc, target, row);
		self.note_removed(id, e);
	}

	/// True when the live entity has the component.
	pub fn has<C: Component>(&self, e: Entity) -> bool {
		let (Some(id), Some(loc)) = (self.registry.get::<C>(), self.entities.locate(e)) else {
			return false;
		};
		self.archetypes[loc.archetype as usize].has(id)
	}

	/// Reads a component through the column flag. Panics if a query holds the column mutably.
	pub fn get<C: Component>(&self, e: Entity) -> Option<Ref<'_, C>> {
		let id = self.registry.get::<C>()?;
		let loc = self.entities.locate(e)?;
		let a = &self.archetypes[loc.archetype as usize];
		let col = a.col(id)?;
		let flag = &a.borrows[col];
		let ok = try_read_lock(flag);
		assert!(
			ok,
			"access conflict: read of component {} while it is mutably borrowed",
			std::any::type_name::<C>()
		);
		// Safety: the shared flag is held for the guard's life; the cell holds a live `C`.
		Some(Ref {
			value: unsafe { &*a.cell(col, loc.row).cast::<C>() },
			flag,
		})
	}

	/// Mutable access through `&mut Store`: needs no flag.
	pub fn get_mut<C: Component>(&mut self, e: Entity) -> Option<&mut C> {
		let id = self.registry.get::<C>()?;
		let loc = self.entities.locate(e)?;
		let a = &self.archetypes[loc.archetype as usize];
		let col = a.col(id)?;
		// Safety: `&mut self` is exclusive; the cell holds a live `C`.
		Some(unsafe { &mut *a.cell(col, loc.row).cast::<C>() })
	}

	/// Marks a component as changed for every change reader (changes are explicit, never automatic).
	pub fn mark_mutated<C: Component>(&mut self, e: Entity) -> bool {
		let (Some(id), Some(loc)) = (self.registry.get::<C>(), self.entities.locate(e)) else {
			return false;
		};
		let a = &mut self.archetypes[loc.archetype as usize];
		match a.col(id) {
			Some(col) => {
				a.mark_mutated(col, loc.row);
				true
			}
			None => false,
		}
	}

	/// Forgets the changes seen by reader `index`: the end of its tick.
	pub fn cycle_changes(&mut self, index: usize) {
		for a in &mut self.archetypes {
			a.clear_reactivity(index);
		}
		for c in self.removed_touched[index].drain(..) {
			self.removed[index][c as usize].fill(0);
		}
	}

	// --- queries ---

	/// A shared query: columns are flagged, several may run at once, a conflict panics.
	pub fn query<Q: QueryData>(&self) -> QueryBorrow<'_, Q, ()> {
		self.query_filtered::<Q, ()>()
	}

	pub fn query_filtered<Q: QueryData, F: QueryFilter>(&self) -> QueryBorrow<'_, Q, F> {
		self.query_for::<Q, F>(0)
	}

	/// As `query_filtered`, with the change filters reading reader `index`.
	pub fn query_for<Q: QueryData, F: QueryFilter>(&self, index: usize) -> QueryBorrow<'_, Q, F> {
		QueryBorrow::owned(self, index, false).unwrap_or_else(|e| panic!("{e}"))
	}

	/// An exclusive query: no flags, conflicts are compile errors.
	pub fn query_mut<Q: QueryData>(&mut self) -> QueryBorrow<'_, Q, ()> {
		self.query_mut_filtered::<Q, ()>()
	}

	pub fn query_mut_filtered<Q: QueryData, F: QueryFilter>(&mut self) -> QueryBorrow<'_, Q, F> {
		QueryBorrow::owned(self, 0, true).expect("exclusive")
	}

	/// Applies a command buffer.
	pub fn apply(&mut self, commands: &mut CommandBuffer) {
		commands.apply(self);
	}
}

#[cfg(test)]
mod tests;

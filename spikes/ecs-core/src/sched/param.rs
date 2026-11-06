//! Rust port of eldritch engine (C++) by its author, Apache-2.0. Throwaway spike, not the core.
//!
//! System parameters: the only handles to the world a system ever receives. Each declares what it reads
//! and writes when the system is built, so the plan knows the access without a second list.

use std::any::TypeId;
use std::sync::{Arc, Mutex, RwLock, RwLockReadGuard, RwLockWriteGuard};

use super::access::{Access, QueryAcc};
use super::world::{Handoff, Resource, SlotKey, World};
use crate::store::{
	Bundle, Chunk, CommandBuffer, Component, Entity, QueryBorrow, QueryData, QueryFilter,
	QueryState, Store,
};

/// Handoff channels a system consumes and produces: the data edges of the plan.
#[derive(Default, Clone, Debug)]
pub struct SystemIo {
	pub consumes: Vec<u32>,
	pub produces: Vec<u32>,
}

/// Collected while a system is built.
#[derive(Default)]
pub struct InitCx {
	pub access: Access,
	pub io: SystemIo,
}

/// One parameter of a system function.
pub trait SystemParam {
	/// Per-system state: resource handles, query states, command buffers, locals.
	type State: Send + 'static;
	type Item<'a>;
	fn init(world: &mut World, cx: &mut InitCx) -> Self::State;
	fn fetch<'a>(state: &'a mut Self::State, world: &'a World) -> Self::Item<'a>;
	/// Applies the buffers this parameter filled; true when there was something.
	fn apply(_state: &mut Self::State, _store: &mut Store) -> bool {
		false
	}
	/// True when this run left something for the boundary.
	fn has_output(_state: &Self::State) -> bool {
		false
	}
}

pub type ParamItem<'a, P> = <P as SystemParam>::Item<'a>;

fn slot_channel<T: Handoff>(world: &mut World) -> u32 {
	world.channel_id_of(TypeId::of::<SlotKey<T>>())
}

// --- resources --------------------------------------------------------------------------------------

/// Shared access to a resource.
pub struct Res<'a, T: Resource>(RwLockReadGuard<'a, T>);

impl<T: Resource> std::ops::Deref for Res<'_, T> {
	type Target = T;
	fn deref(&self) -> &T {
		&self.0
	}
}

impl<T: Resource> SystemParam for Res<'_, T> {
	type State = Arc<RwLock<T>>;
	type Item<'a> = Res<'a, T>;
	fn init(world: &mut World, cx: &mut InitCx) -> Self::State {
		let ch = world.channel_id_of(TypeId::of::<T>());
		cx.access.read_channel(ch);
		world
			.resource_handle::<T>()
			.unwrap_or_else(|| panic!("resource {} is missing", std::any::type_name::<T>()))
	}
	fn fetch<'a>(state: &'a mut Self::State, _world: &'a World) -> Res<'a, T> {
		Res(state.read().expect("resource lock"))
	}
}

/// Exclusive access to a resource.
pub struct ResMut<'a, T: Resource>(RwLockWriteGuard<'a, T>);

impl<T: Resource> std::ops::Deref for ResMut<'_, T> {
	type Target = T;
	fn deref(&self) -> &T {
		&self.0
	}
}

impl<T: Resource> std::ops::DerefMut for ResMut<'_, T> {
	fn deref_mut(&mut self) -> &mut T {
		&mut self.0
	}
}

impl<T: Resource> SystemParam for ResMut<'_, T> {
	type State = Arc<RwLock<T>>;
	type Item<'a> = ResMut<'a, T>;
	fn init(world: &mut World, cx: &mut InitCx) -> Self::State {
		let ch = world.channel_id_of(TypeId::of::<T>());
		cx.access.write_channel(ch);
		world
			.resource_handle::<T>()
			.unwrap_or_else(|| panic!("resource {} is missing", std::any::type_name::<T>()))
	}
	fn fetch<'a>(state: &'a mut Self::State, _world: &'a World) -> ResMut<'a, T> {
		ResMut(state.write().expect("resource lock"))
	}
}

// --- queries ----------------------------------------------------------------------------------------

/// A query over the store, with the column flags held for the system's run.
pub struct Query<'a, Q: QueryData, F: QueryFilter = ()> {
	borrow: QueryBorrow<'a, Q, F>,
	world: &'a World,
}

impl<'a, Q: QueryData, F: QueryFilter> Query<'a, Q, F> {
	pub fn iter(&mut self) -> crate::store::Iter<'_, Q, F> {
		self.borrow.iter()
	}

	pub fn count(&mut self) -> usize {
		self.borrow.count()
	}

	pub fn chunks(&mut self) -> crate::store::Batches<'_, Q> {
		self.borrow.chunks()
	}

	pub fn batches(&mut self, rows: usize) -> crate::store::Batches<'_, Q> {
		self.borrow.batches(rows)
	}

	/// Runs `f` on every batch of `rows` rows on the world's executor (each row is in exactly one batch).
	pub fn par_chunks(&mut self, rows: usize, f: impl Fn(Chunk<'_, Q>) + Sync) {
		let exec = self.world.executor();
		let batches: Vec<Mutex<Option<Chunk<'_, Q>>>> = self
			.borrow
			.batches(rows)
			.map(|c| Mutex::new(Some(c)))
			.collect();
		exec.run_tasks(batches.len(), &|i| {
			let chunk = batches[i].lock().expect("batch").take();
			if let Some(c) = chunk {
				f(c);
			}
		});
	}

	/// Runs `f` on every matching item, in batches on the world's executor. Results must not depend on
	/// the order of items (each item is visited once).
	pub fn par_for_each(&mut self, rows: usize, f: impl Fn(Q::Item<'_>) + Sync) {
		let exec = self.world.executor();
		let batches: Vec<Mutex<Option<Chunk<'_, Q>>>> = self
			.borrow
			.batches(rows)
			.map(|c| Mutex::new(Some(c)))
			.collect();
		exec.run_tasks(batches.len(), &|i| {
			let chunk = batches[i].lock().expect("batch").take();
			if let Some(c) = chunk {
				c.for_each(&f);
			}
		});
	}
}

impl<Q: QueryData + 'static, F: QueryFilter> SystemParam for Query<'_, Q, F> {
	type State = QueryState<Q, F>;
	type Item<'a> = Query<'a, Q, F>;
	fn init(world: &mut World, cx: &mut InitCx) -> Self::State {
		let state = QueryState::<Q, F>::new_registering(world.store.registry_mut());
		cx.access.add_query(QueryAcc::from(&state.access()));
		state
	}
	fn fetch<'a>(state: &'a mut Self::State, world: &'a World) -> Query<'a, Q, F> {
		Query {
			borrow: state.borrow(&world.store),
			world,
		}
	}
}

// --- commands ---------------------------------------------------------------------------------------

/// Deferred structural changes, applied at the stage boundary in the fixed system order.
pub struct Commands<'a> {
	buf: &'a mut CommandBuffer,
	store: &'a Store,
}

impl Commands<'_> {
	/// A handle for an entity that exists after the boundary.
	pub fn spawn<B: Bundle>(&mut self, bundle: B) -> Entity {
		let e = self.store.reserve_entity();
		self.buf.spawn_reserved(e, bundle);
		e
	}

	pub fn despawn(&mut self, e: Entity) {
		self.buf.despawn(e);
	}

	pub fn insert<C: Component>(&mut self, e: Entity, c: C) {
		self.buf.insert(e, c);
	}

	pub fn remove<C: Component>(&mut self, e: Entity) {
		self.buf.remove::<C>(e);
	}

	pub fn mark_mutated<C: Component>(&mut self, e: Entity) {
		self.buf.mark_mutated::<C>(e);
	}
}

impl SystemParam for Commands<'_> {
	type State = CommandBuffer;
	type Item<'a> = Commands<'a>;
	fn init(_world: &mut World, _cx: &mut InitCx) -> Self::State {
		CommandBuffer::new()
	}
	fn fetch<'a>(state: &'a mut Self::State, world: &'a World) -> Commands<'a> {
		Commands {
			buf: state,
			store: &world.store,
		}
	}
	fn apply(state: &mut Self::State, store: &mut Store) -> bool {
		let any = !state.is_empty();
		if any {
			state.apply(store);
		}
		any
	}
	fn has_output(state: &Self::State) -> bool {
		!state.is_empty()
	}
}

// --- locals -----------------------------------------------------------------------------------------

/// State private to one system, kept between runs.
pub struct Local<'a, T: Default + Send + 'static>(&'a mut T);

impl<T: Default + Send + 'static> std::ops::Deref for Local<'_, T> {
	type Target = T;
	fn deref(&self) -> &T {
		self.0
	}
}

impl<T: Default + Send + 'static> std::ops::DerefMut for Local<'_, T> {
	fn deref_mut(&mut self) -> &mut T {
		self.0
	}
}

impl<T: Default + Send + 'static> SystemParam for Local<'_, T> {
	type State = T;
	type Item<'a> = Local<'a, T>;
	fn init(_world: &mut World, _cx: &mut InitCx) -> T {
		T::default()
	}
	fn fetch<'a>(state: &'a mut T, _world: &'a World) -> Local<'a, T> {
		Local(state)
	}
}

// --- handoff inputs and outputs ---------------------------------------------------------------------

/// The value another system returned this tick (shared; any number of consumers).
pub struct In<'a, T: Handoff>(RwLockReadGuard<'a, T>);

impl<T: Handoff> std::ops::Deref for In<'_, T> {
	type Target = T;
	fn deref(&self) -> &T {
		&self.0
	}
}

impl<T: Handoff> SystemParam for In<'_, T> {
	type State = Arc<RwLock<T>>;
	type Item<'a> = In<'a, T>;
	fn init(world: &mut World, cx: &mut InitCx) -> Self::State {
		let ch = slot_channel::<T>(world);
		cx.access.read_channel(ch);
		cx.io.consumes.push(ch);
		world.slot_handle::<T>()
	}
	fn fetch<'a>(state: &'a mut Self::State, _world: &'a World) -> In<'a, T> {
		In(state.read().expect("slot"))
	}
}

/// The returned value, to transform in place.
pub struct InMut<'a, T: Handoff>(RwLockWriteGuard<'a, T>);

impl<T: Handoff> std::ops::Deref for InMut<'_, T> {
	type Target = T;
	fn deref(&self) -> &T {
		&self.0
	}
}

impl<T: Handoff> std::ops::DerefMut for InMut<'_, T> {
	fn deref_mut(&mut self) -> &mut T {
		&mut self.0
	}
}

impl<T: Handoff> SystemParam for InMut<'_, T> {
	type State = Arc<RwLock<T>>;
	type Item<'a> = InMut<'a, T>;
	fn init(world: &mut World, cx: &mut InitCx) -> Self::State {
		let ch = slot_channel::<T>(world);
		cx.access.write_channel(ch);
		cx.io.consumes.push(ch);
		world.slot_handle::<T>()
	}
	fn fetch<'a>(state: &'a mut Self::State, _world: &'a World) -> InMut<'a, T> {
		InMut(state.write().expect("slot"))
	}
}

/// The returned value, moved out (the slot is left empty). At most one taker.
pub struct InTake<'a, T: Handoff>(RwLockWriteGuard<'a, T>);

impl<T: Handoff> InTake<'_, T> {
	pub fn take(&mut self) -> T {
		std::mem::take(&mut *self.0)
	}
}

impl<T: Handoff> std::ops::Deref for InTake<'_, T> {
	type Target = T;
	fn deref(&self) -> &T {
		&self.0
	}
}

impl<T: Handoff> SystemParam for InTake<'_, T> {
	type State = Arc<RwLock<T>>;
	type Item<'a> = InTake<'a, T>;
	fn init(world: &mut World, cx: &mut InitCx) -> Self::State {
		let ch = slot_channel::<T>(world);
		cx.access.write_channel(ch);
		cx.io.consumes.push(ch);
		world.slot_handle::<T>()
	}
	fn fetch<'a>(state: &'a mut Self::State, _world: &'a World) -> InTake<'a, T> {
		InTake(state.write().expect("slot"))
	}
}

/// A cleared output slot to fill in place (reuses the slot's buffers; the alternative to returning a value).
pub struct Out<'a, T: Handoff>(RwLockWriteGuard<'a, T>);

impl<T: Handoff> std::ops::Deref for Out<'_, T> {
	type Target = T;
	fn deref(&self) -> &T {
		&self.0
	}
}

impl<T: Handoff> std::ops::DerefMut for Out<'_, T> {
	fn deref_mut(&mut self) -> &mut T {
		&mut self.0
	}
}

impl<T: Handoff> SystemParam for Out<'_, T> {
	type State = Arc<RwLock<T>>;
	type Item<'a> = Out<'a, T>;
	fn init(world: &mut World, cx: &mut InitCx) -> Self::State {
		let ch = slot_channel::<T>(world);
		cx.access.write_channel(ch);
		cx.io.produces.push(ch);
		world.slot_handle::<T>()
	}
	fn fetch<'a>(state: &'a mut Self::State, _world: &'a World) -> Out<'a, T> {
		let mut g = state.write().expect("slot");
		g.clear();
		Out(g)
	}
}

// --- tuples -----------------------------------------------------------------------------------------

macro_rules! tuple_param {
	($($P:ident),*) => {
		#[allow(non_snake_case, unused_variables, unused_mut, clippy::unused_unit)]
		impl<$($P: SystemParam),*> SystemParam for ($($P,)*) {
			type State = ($($P::State,)*);
			type Item<'a> = ($($P::Item<'a>,)*);
			fn init(world: &mut World, cx: &mut InitCx) -> Self::State {
				($($P::init(world, cx),)*)
			}
			fn fetch<'a>(state: &'a mut Self::State, world: &'a World) -> Self::Item<'a> {
				let ($($P,)*) = state;
				($($P::fetch($P, world),)*)
			}
			fn apply(state: &mut Self::State, store: &mut Store) -> bool {
				let ($($P,)*) = state;
				let mut any = false;
				$(any |= $P::apply($P, store);)*
				any
			}
			fn has_output(state: &Self::State) -> bool {
				let ($($P,)*) = state;
				false $(|| $P::has_output($P))*
			}
		}
	};
}

tuple_param!();
tuple_param!(A);
tuple_param!(A, B);
tuple_param!(A, B, C);
tuple_param!(A, B, C, D);
tuple_param!(A, B, C, D, E);
tuple_param!(A, B, C, D, E, F);
tuple_param!(A, B, C, D, E, F, G);
tuple_param!(A, B, C, D, E, F, G, H);

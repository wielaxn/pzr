//! Partial Rust port of the author's own engine (C++).
//!
//! System parameters: the only handles to the app a system ever receives. Each declares what it reads and writes
//! when the system is built, so the plan knows the access without a second list. A parameter is `Res`, `ResMut`,
//! `Query`, `Commands`, `In` or `Out`, or a tuple of them.

use std::any::TypeId;
use std::marker::PhantomData;
use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};

use hecs::{Bundle, Component, DynamicBundle, Entity, Fetch, World};

use crate::access::Access;
use crate::graph::PlanError;
use crate::resources::{Filling, Handoff, Ids, Resource, Resources, Slot, lock_read, lock_write};

/// The handoff channels a system consumes and produces: the data edges of the plan.
#[derive(Default, Clone, Debug)]
pub struct SystemIo {
	pub consumes: Vec<u32>,
	pub produces: Vec<u32>,
}

/// Collected while a system is built.
pub struct InitCx<'a> {
	pub(crate) resources: &'a mut Resources,
	pub(crate) ids: &'a mut Ids,
	pub(crate) access: Access,
	pub(crate) io: SystemIo,
	pub(crate) system: &'a str,
}

impl<'a> InitCx<'a> {
	pub(crate) fn new(
		resources: &'a mut Resources,
		ids: &'a mut Ids,
		system: &'a str,
	) -> Self {
		Self {
			resources,
			ids,
			access: Access::default(),
			io: SystemIo::default(),
			system,
		}
	}

	fn resource<T: Resource>(&self) -> Result<Arc<RwLock<T>>, PlanError> {
		self.resources.handle::<T>().ok_or_else(|| PlanError::MissingResource {
			system: self.system.to_owned(),
			resource: std::any::type_name::<T>(),
		})
	}

	pub(crate) fn slot_channel<T: Handoff>(&mut self) -> u32 {
		self.ids.handoff_channel::<T>()
	}
}

/// One parameter of a system function.
pub trait SystemParam {
	/// Per-system state: resource handles, command buffers.
	type State: Send + 'static;
	type Item<'a>;

	fn init(cx: &mut InitCx<'_>) -> Result<Self::State, PlanError>;

	fn fetch<'a>(
		state: &'a mut Self::State,
		world: &'a World,
	) -> Self::Item<'a>;

	/// Applies the commands this parameter recorded; the boundary after the stage.
	fn apply(
		_state: &mut Self::State,
		_world: &mut World,
	) {
	}

	/// True when this run left commands for the boundary.
	fn has_output(_state: &Self::State) -> bool {
		false
	}
}

pub type ParamItem<'a, P> = <P as SystemParam>::Item<'a>;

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

	fn init(cx: &mut InitCx<'_>) -> Result<Self::State, PlanError> {
		let handle = cx.resource::<T>()?;
		let channel = cx.ids.channel(TypeId::of::<T>());
		cx.access.read_channel(channel);
		Ok(handle)
	}

	fn fetch<'a>(
		state: &'a mut Self::State,
		_world: &'a World,
	) -> Res<'a, T> {
		Res(lock_read(state))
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

	fn init(cx: &mut InitCx<'_>) -> Result<Self::State, PlanError> {
		let handle = cx.resource::<T>()?;
		let channel = cx.ids.channel(TypeId::of::<T>());
		cx.access.write_channel(channel);
		Ok(handle)
	}

	fn fetch<'a>(
		state: &'a mut Self::State,
		_world: &'a World,
	) -> ResMut<'a, T> {
		ResMut(lock_write(state))
	}
}

/// A resource that may be missing: `None` when no plugin had inserted the resource by the time the system was
/// registered (the plugins before it in build order), the same access as `Res<T>` when it was.
impl<T: Resource> SystemParam for Option<Res<'_, T>> {
	type State = Option<Arc<RwLock<T>>>;
	type Item<'a> = Option<Res<'a, T>>;

	fn init(cx: &mut InitCx<'_>) -> Result<Self::State, PlanError> {
		let handle = cx.resources.handle::<T>();
		if handle.is_some() {
			let channel = cx.ids.channel(TypeId::of::<T>());
			cx.access.read_channel(channel);
		} else {
			cx.resources.note_missed::<T>(cx.system);
		}
		Ok(handle)
	}

	fn fetch<'a>(
		state: &'a mut Self::State,
		_world: &'a World,
	) -> Option<Res<'a, T>> {
		state.as_ref().map(|handle| Res(lock_read(handle)))
	}
}

/// A resource that may be missing, written when present: see `Option<Res<T>>`.
impl<T: Resource> SystemParam for Option<ResMut<'_, T>> {
	type State = Option<Arc<RwLock<T>>>;
	type Item<'a> = Option<ResMut<'a, T>>;

	fn init(cx: &mut InitCx<'_>) -> Result<Self::State, PlanError> {
		let handle = cx.resources.handle::<T>();
		if handle.is_some() {
			let channel = cx.ids.channel(TypeId::of::<T>());
			cx.access.write_channel(channel);
		} else {
			cx.resources.note_missed::<T>(cx.system);
		}
		Ok(handle)
	}

	fn fetch<'a>(
		state: &'a mut Self::State,
		_world: &'a World,
	) -> Option<ResMut<'a, T>> {
		state.as_ref().map(|handle| ResMut(lock_write(handle)))
	}
}

// --- queries ----------------------------------------------------------------------------------------

/// A hecs query over the entities. It dereferences to `hecs::QueryBorrow`, so `iter`, `with`, `without`,
/// `view` and the rest are hecs's own. The component access is read from the query type.
pub struct Query<'a, Q: hecs::Query>(hecs::QueryBorrow<'a, Q>);

impl<'a, Q: hecs::Query> std::ops::Deref for Query<'a, Q> {
	type Target = hecs::QueryBorrow<'a, Q>;

	fn deref(&self) -> &Self::Target {
		&self.0
	}
}

impl<Q: hecs::Query> std::ops::DerefMut for Query<'_, Q> {
	fn deref_mut(&mut self) -> &mut Self::Target {
		&mut self.0
	}
}

impl<Q: hecs::Query + 'static> SystemParam for Query<'_, Q> {
	type State = ();
	type Item<'a> = Query<'a, Q>;

	fn init(cx: &mut InitCx<'_>) -> Result<(), PlanError> {
		let mut borrows = Vec::new();
		<Q::Fetch as Fetch>::for_each_borrow(|type_id, mutable| borrows.push((type_id, mutable)));
		for (type_id, mutable) in borrows {
			let id = cx.ids.component(type_id);
			if mutable {
				cx.access.write_component(id);
			} else {
				cx.access.read_component(id);
			}
		}
		Ok(())
	}

	fn fetch<'a>(
		_state: &'a mut (),
		world: &'a World,
	) -> Query<'a, Q> {
		Query(world.query::<Q>())
	}
}

// --- commands ---------------------------------------------------------------------------------------

#[derive(Default)]
pub struct CommandsState {
	buffer: hecs::CommandBuffer,
	used: bool,
}

/// Deferred structural changes, applied at the boundary after the stage in the order of the reference run.
pub struct Commands<'a> {
	state: &'a mut CommandsState,
	world: &'a World,
}

impl Commands<'_> {
	/// An entity that exists after the boundary; its id is valid now.
	pub fn spawn(
		&mut self,
		components: impl DynamicBundle,
	) -> Entity {
		let entity = self.world.reserve_entity();
		self.state.used = true;
		self.state.buffer.insert(entity, components);
		entity
	}

	pub fn despawn(
		&mut self,
		entity: Entity,
	) {
		self.state.used = true;
		self.state.buffer.despawn(entity);
	}

	pub fn insert(
		&mut self,
		entity: Entity,
		components: impl DynamicBundle,
	) {
		self.state.used = true;
		self.state.buffer.insert(entity, components);
	}

	pub fn insert_one(
		&mut self,
		entity: Entity,
		component: impl Component,
	) {
		self.state.used = true;
		self.state.buffer.insert_one(entity, component);
	}

	pub fn remove<T: Bundle + 'static>(
		&mut self,
		entity: Entity,
	) {
		self.state.used = true;
		self.state.buffer.remove::<T>(entity);
	}

	pub fn remove_one<T: Component>(
		&mut self,
		entity: Entity,
	) {
		self.state.used = true;
		self.state.buffer.remove_one::<T>(entity);
	}
}

impl SystemParam for Commands<'_> {
	type State = CommandsState;
	type Item<'a> = Commands<'a>;

	fn init(_cx: &mut InitCx<'_>) -> Result<CommandsState, PlanError> {
		Ok(CommandsState::default())
	}

	fn fetch<'a>(
		state: &'a mut CommandsState,
		world: &'a World,
	) -> Commands<'a> {
		Commands {
			state,
			world,
		}
	}

	fn apply(
		state: &mut CommandsState,
		world: &mut World,
	) {
		if state.used {
			state.buffer.run_on(world);
			state.used = false;
		}
	}

	fn has_output(state: &CommandsState) -> bool {
		state.used
	}
}

// --- handoff inputs and outputs ---------------------------------------------------------------------

/// The value another system returned or filled this tick (shared; any number of consumers).
pub struct In<'a, T: Handoff>(RwLockReadGuard<'a, T>);

impl<T: Handoff> std::ops::Deref for In<'_, T> {
	type Target = T;

	fn deref(&self) -> &T {
		&self.0
	}
}

impl<T: Handoff> SystemParam for In<'_, T> {
	type State = Arc<Slot<T>>;
	type Item<'a> = In<'a, T>;

	fn init(cx: &mut InitCx<'_>) -> Result<Self::State, PlanError> {
		let channel = cx.slot_channel::<T>();
		cx.access.read_channel(channel);
		cx.io.consumes.push(channel);
		Ok(cx.resources.slot::<T>())
	}

	fn fetch<'a>(
		state: &'a mut Self::State,
		_world: &'a World,
	) -> In<'a, T> {
		In(state.read())
	}
}

/// A cleared output slot to fill in place; the slot keeps its buffers between ticks.
pub struct Out<'a, T: Handoff>(Filling<'a, T>);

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
	type State = Arc<Slot<T>>;
	type Item<'a> = Out<'a, T>;

	fn init(cx: &mut InitCx<'_>) -> Result<Self::State, PlanError> {
		let channel = cx.slot_channel::<T>();
		cx.access.write_channel(channel);
		cx.io.produces.push(channel);
		Ok(cx.resources.slot::<T>())
	}

	fn fetch<'a>(
		state: &'a mut Self::State,
		_world: &'a World,
	) -> Out<'a, T> {
		Out(state.write_cleared())
	}
}

/// Whether the producer of the handoff `T` left anything this tick, read from the producer's flag without taking the
/// slot's lock. For a system that has other work to do and only needs to know whether there is news: `any()` is false
/// only when the value is certainly empty (a type whose `Handoff::is_empty` is the default is always "filled"). Like
/// `In<T>` it orders the system after the producer.
pub struct Filled<T: Handoff> {
	any: bool,
	_marker: PhantomData<fn() -> T>,
}

impl<T: Handoff> Filled<T> {
	pub fn any(&self) -> bool {
		self.any
	}
}

impl<T: Handoff> SystemParam for Filled<T> {
	type State = Arc<Slot<T>>;
	type Item<'a> = Filled<T>;

	fn init(cx: &mut InitCx<'_>) -> Result<Self::State, PlanError> {
		let channel = cx.slot_channel::<T>();
		cx.access.read_channel(channel);
		cx.io.consumes.push(channel);
		Ok(cx.resources.slot::<T>())
	}

	fn fetch<'a>(
		state: &'a mut Self::State,
		_world: &'a World,
	) -> Filled<T> {
		Filled {
			any: state.is_filled(),
			_marker: PhantomData,
		}
	}
}

// --- per-system state -------------------------------------------------------------------------------

/// State that belongs to one system and lasts between its runs; starts as `T::default()`. It declares no access.
pub struct Local<'a, T: Send + 'static>(&'a mut T);

impl<T: Send + 'static> std::ops::Deref for Local<'_, T> {
	type Target = T;

	fn deref(&self) -> &T {
		self.0
	}
}

impl<T: Send + 'static> std::ops::DerefMut for Local<'_, T> {
	fn deref_mut(&mut self) -> &mut T {
		self.0
	}
}

impl<T: Default + Send + 'static> SystemParam for Local<'_, T> {
	type State = T;
	type Item<'a> = Local<'a, T>;

	fn init(_cx: &mut InitCx<'_>) -> Result<T, PlanError> {
		Ok(T::default())
	}

	fn fetch<'a>(
		state: &'a mut T,
		_world: &'a World,
	) -> Local<'a, T> {
		Local(state)
	}
}

// --- tuples -----------------------------------------------------------------------------------------

macro_rules! tuple_param {
	($($P:ident),*) => {
		#[allow(non_snake_case, unused_variables, unused_mut, clippy::unused_unit)]
		impl<$($P: SystemParam),*> SystemParam for ($($P,)*) {
			type State = ($($P::State,)*);
			type Item<'a> = ($($P::Item<'a>,)*);

			fn init(cx: &mut InitCx<'_>) -> Result<Self::State, PlanError> {
				Ok(($($P::init(cx)?,)*))
			}

			fn fetch<'a>(state: &'a mut Self::State, world: &'a World) -> Self::Item<'a> {
				let ($($P,)*) = state;
				($($P::fetch($P, world),)*)
			}

			fn apply(state: &mut Self::State, world: &mut World) {
				let ($($P,)*) = state;
				$($P::apply($P, world);)*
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

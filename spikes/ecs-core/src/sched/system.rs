//! Rust port of eldritch engine (C++) by its author, Apache-2.0. Throwaway spike, not the core.
//!
//! Systems: plain functions whose parameters declare their access, an erased form the plan stores, and the
//! output of a system (a handoff value).

use std::marker::PhantomData;
use std::sync::{Arc, RwLock};

use super::access::Access;
use super::param::{InitCx, ParamItem, SystemIo, SystemParam};
use super::world::{AnySlot, Handoff, SlotKey, World};
use crate::store::Store;

/// What a system returns: nothing, or a value that other systems take as `In<T>`.
pub trait SystemOutput: 'static {
	type State: Send + 'static;
	fn init(world: &mut World, cx: &mut InitCx) -> Self::State;
	fn deliver(self, state: &mut Self::State);
}

impl SystemOutput for () {
	type State = ();
	fn init(_: &mut World, _: &mut InitCx) {}
	fn deliver(self, _: &mut ()) {}
}

fn output_slot<T: Handoff>(world: &mut World, cx: &mut InitCx) -> Arc<RwLock<T>> {
	let ch = world.channel_id_of(std::any::TypeId::of::<SlotKey<T>>());
	cx.access.write_channel(ch);
	cx.io.produces.push(ch);
	world.slot_handle::<T>()
}

impl<T: Handoff> SystemOutput for T {
	type State = Arc<RwLock<T>>;
	fn init(world: &mut World, cx: &mut InitCx) -> Self::State {
		output_slot::<T>(world, cx)
	}
	fn deliver(self, state: &mut Self::State) {
		*state.write().expect("slot") = self;
	}
}

impl<T: Handoff> SystemOutput for Option<T> {
	type State = Arc<RwLock<T>>;
	fn init(world: &mut World, cx: &mut InitCx) -> Self::State {
		output_slot::<T>(world, cx)
	}
	fn deliver(self, state: &mut Self::State) {
		if let Some(v) = self {
			*state.write().expect("slot") = v;
		}
	}
}

/// A system as the plan stores it.
pub trait ErasedSystem: Send {
	fn name(&self) -> &str;
	fn access(&self) -> &Access;
	fn io(&self) -> &SystemIo;
	/// Runs against the shared world; true when the run left commands for the boundary.
	fn run(&mut self, world: &World) -> bool;
	/// Applies the commands of the last run; true when there were any.
	fn apply_commands(&mut self, store: &mut Store) -> bool;
}

/// A function the scheduler can call with its parameters fetched.
pub trait SystemParamFunction<Marker>: Send + Sync + 'static {
	type Param: SystemParam;
	type Out: SystemOutput;
	fn run(&mut self, param: ParamItem<'_, Self::Param>) -> Self::Out;
}

macro_rules! impl_system_function {
	($($P:ident),*) => {
		#[allow(non_snake_case, unused_variables)]
		impl<Out, Func, $($P: SystemParam),*> SystemParamFunction<fn($($P,)*) -> Out> for Func
		where
			Func: Send + Sync + 'static,
			for<'a> &'a mut Func: FnMut($($P),*) -> Out + FnMut($(ParamItem<$P>),*) -> Out,
			Out: SystemOutput,
		{
			type Param = ($($P,)*);
			type Out = Out;
			fn run(&mut self, param: ParamItem<'_, ($($P,)*)>) -> Out {
				fn call_inner<Out, $($P),*>(mut f: impl FnMut($($P),*) -> Out, $($P: $P),*) -> Out {
					f($($P),*)
				}
				let ($($P,)*) = param;
				call_inner(self, $($P),*)
			}
		}
	};
}

impl_system_function!();
impl_system_function!(A);
impl_system_function!(A, B);
impl_system_function!(A, B, C);
impl_system_function!(A, B, C, D);
impl_system_function!(A, B, C, D, E);
impl_system_function!(A, B, C, D, E, F);
impl_system_function!(A, B, C, D, E, F, G);
impl_system_function!(A, B, C, D, E, F, G, H);

/// A function with its per-system state.
pub struct FunctionSystem<M, F: SystemParamFunction<M>> {
	f: F,
	name: String,
	param: <F::Param as SystemParam>::State,
	out: <F::Out as SystemOutput>::State,
	access: Access,
	io: SystemIo,
	skip_if_empty: Vec<Arc<dyn AnySlot>>,
	_m: PhantomData<fn() -> M>,
}

impl<M, F: SystemParamFunction<M>> ErasedSystem for FunctionSystem<M, F>
where
	M: 'static,
{
	fn name(&self) -> &str {
		&self.name
	}
	fn access(&self) -> &Access {
		&self.access
	}
	fn io(&self) -> &SystemIo {
		&self.io
	}
	fn run(&mut self, world: &World) -> bool {
		if self.skip_if_empty.iter().any(|s| s.is_empty()) {
			return false;
		}
		let item = <F::Param as SystemParam>::fetch(&mut self.param, world);
		let out = self.f.run(item);
		out.deliver(&mut self.out);
		<F::Param as SystemParam>::has_output(&self.param)
	}
	fn apply_commands(&mut self, store: &mut Store) -> bool {
		<F::Param as SystemParam>::apply(&mut self.param, store)
	}
}

/// Anything that can become a system.
pub trait IntoSystem<Marker>: Sized {
	fn into_system(self, name: &str, world: &mut World) -> Box<dyn ErasedSystem>;
	/// As `into_system`, and the system does not run when the handoff `T` of this tick is empty.
	fn into_system_skipping<T: Handoff>(
		self,
		name: &str,
		world: &mut World,
	) -> Box<dyn ErasedSystem>;
}

impl<M: 'static, F: SystemParamFunction<M>> IntoSystem<M> for F {
	fn into_system(self, name: &str, world: &mut World) -> Box<dyn ErasedSystem> {
		Box::new(build(self, name, world, Vec::new()))
	}
	fn into_system_skipping<T: Handoff>(
		self,
		name: &str,
		world: &mut World,
	) -> Box<dyn ErasedSystem> {
		let slot: Arc<dyn AnySlot> = world.slot_handle::<T>();
		Box::new(build(self, name, world, vec![slot]))
	}
}

fn build<M: 'static, F: SystemParamFunction<M>>(
	f: F,
	name: &str,
	world: &mut World,
	skip_if_empty: Vec<Arc<dyn AnySlot>>,
) -> FunctionSystem<M, F> {
	let mut cx = InitCx::default();
	let param = <F::Param as SystemParam>::init(world, &mut cx);
	let out = <F::Out as SystemOutput>::init(world, &mut cx);
	FunctionSystem {
		f,
		name: name.to_owned(),
		param,
		out,
		access: cx.access,
		io: cx.io,
		skip_if_empty,
		_m: PhantomData,
	}
}

/// A system made from a closure and a hand-written access list: for synthetic systems in tests and benchmarks.
pub struct ClosureSystem {
	pub name: String,
	pub access: Access,
	pub io: SystemIo,
	pub body: Box<dyn FnMut(&World) + Send>,
}

impl ErasedSystem for ClosureSystem {
	fn name(&self) -> &str {
		&self.name
	}
	fn access(&self) -> &Access {
		&self.access
	}
	fn io(&self) -> &SystemIo {
		&self.io
	}
	fn run(&mut self, world: &World) -> bool {
		(self.body)(world);
		false
	}
	fn apply_commands(&mut self, _: &mut Store) -> bool {
		false
	}
}

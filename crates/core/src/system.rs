//! Partial Rust port of the author's own engine (C++).
//!
//! Systems: plain functions whose parameters declare their access, an erased form the plan stores, and the
//! output of a system (a handoff value).

use std::marker::PhantomData;
use std::sync::Arc;

use hecs::World;

use crate::access::Access;
use crate::graph::PlanError;
use crate::param::{InitCx, ParamItem, SystemIo, SystemParam};
use crate::resources::{Handoff, Ids, Resources, Slot};

/// What a system returns: nothing, or a value that other systems take as `In<T>`.
pub trait SystemOutput: 'static {
	type State: Send + 'static;

	fn init(cx: &mut InitCx<'_>) -> Self::State;

	fn deliver(
		self,
		state: &mut Self::State,
	);
}

impl SystemOutput for () {
	type State = ();

	fn init(_: &mut InitCx<'_>) {}

	fn deliver(
		self,
		_: &mut (),
	) {
	}
}

impl<T: Handoff> SystemOutput for T {
	type State = Arc<Slot<T>>;

	fn init(cx: &mut InitCx<'_>) -> Self::State {
		let channel = cx.slot_channel::<T>();
		cx.access.write_channel(channel);
		cx.io.produces.push(channel);
		cx.resources.slot::<T>()
	}

	fn deliver(
		self,
		state: &mut Self::State,
	) {
		state.put(self);
	}
}

/// A system as the plan stores it.
pub trait ErasedSystem: Send {
	fn name(&self) -> &str;

	fn access(&self) -> &Access;

	fn io(&self) -> &SystemIo;

	/// Runs against the shared world; true when the run left commands for the boundary.
	fn run(
		&mut self,
		world: &World,
	) -> bool;

	/// Runs with the whole world to change; what an exclusive system overrides. Others run as `run` does.
	fn run_exclusive(
		&mut self,
		world: &mut World,
		_resources: &Resources,
	) -> bool {
		self.run(world)
	}

	/// Applies the commands of the last run.
	fn apply_commands(
		&mut self,
		world: &mut World,
	);
}

/// A function the scheduler can call with its parameters fetched.
pub trait SystemParamFunction<Marker>: Send + Sync + 'static {
	type Param: SystemParam;
	type Out: SystemOutput;

	fn run(
		&mut self,
		param: ParamItem<'_, Self::Param>,
	) -> Self::Out;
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
				#[allow(clippy::too_many_arguments)]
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
	_marker: PhantomData<fn() -> M>,
}

impl<M: 'static, F: SystemParamFunction<M>> ErasedSystem for FunctionSystem<M, F> {
	fn name(&self) -> &str {
		&self.name
	}

	fn access(&self) -> &Access {
		&self.access
	}

	fn io(&self) -> &SystemIo {
		&self.io
	}

	fn run(
		&mut self,
		world: &World,
	) -> bool {
		let item = <F::Param as SystemParam>::fetch(&mut self.param, world);
		let out = self.f.run(item);
		out.deliver(&mut self.out);
		<F::Param as SystemParam>::has_output(&self.param)
	}

	fn apply_commands(
		&mut self,
		world: &mut World,
	) {
		<F::Param as SystemParam>::apply(&mut self.param, world);
	}
}

/// Anything that can become a system: a function (or closure) of up to eight system parameters.
pub trait IntoSystem<Marker>: Sized {
	fn into_system(
		self,
		name: &str,
		resources: &mut Resources,
		ids: &mut Ids,
	) -> Result<Box<dyn ErasedSystem>, PlanError>;
}

impl<M: 'static, F: SystemParamFunction<M>> IntoSystem<M> for F {
	fn into_system(
		self,
		name: &str,
		resources: &mut Resources,
		ids: &mut Ids,
	) -> Result<Box<dyn ErasedSystem>, PlanError> {
		let mut cx = InitCx::new(resources, ids, name);
		let param = <F::Param as SystemParam>::init(&mut cx)?;
		let out = <F::Out as SystemOutput>::init(&mut cx);
		Ok(Box::new(FunctionSystem {
			f: self,
			name: name.to_owned(),
			param,
			out,
			access: cx.access,
			io: cx.io,
			_marker: PhantomData,
		}))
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

	fn run(
		&mut self,
		world: &World,
	) -> bool {
		(self.body)(world);
		false
	}

	fn apply_commands(
		&mut self,
		_: &mut World,
	) {
	}
}

type ExclusiveBody = Box<dyn FnMut(&mut World, &Resources) + Send>;

/// A system that gets the whole world to change and the resources, and runs alone: it conflicts with every
/// other system of its stage.
pub struct ExclusiveSystem {
	name: String,
	access: Access,
	io: SystemIo,
	body: ExclusiveBody,
}

impl ExclusiveSystem {
	pub fn new(
		name: &str,
		body: impl FnMut(&mut World, &Resources) + Send + 'static,
	) -> Self {
		Self {
			name: name.to_owned(),
			access: Access::exclusive(),
			io: SystemIo::default(),
			body: Box::new(body),
		}
	}
}

impl ErasedSystem for ExclusiveSystem {
	fn name(&self) -> &str {
		&self.name
	}

	fn access(&self) -> &Access {
		&self.access
	}

	fn io(&self) -> &SystemIo {
		&self.io
	}

	fn run(
		&mut self,
		_: &World,
	) -> bool {
		panic!("exclusive system {} needs the world to itself", self.name);
	}

	fn run_exclusive(
		&mut self,
		world: &mut World,
		resources: &Resources,
	) -> bool {
		(self.body)(world, resources);
		false
	}

	fn apply_commands(
		&mut self,
		_: &mut World,
	) {
	}
}

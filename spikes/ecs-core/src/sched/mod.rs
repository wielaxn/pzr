//! Rust port of eldritch engine (C++) by its author, Apache-2.0. Throwaway spike, not the core.
//!
//! A minimal scheduler core: systems with access declared by their parameter types, plugins registering
//! into named stages, the single planner and the federated per-plugin graph, typed handoff with chain
//! fusion, and a serial and a pool executor behind one trait. No `unsafe` here.

pub mod access;
pub mod app;
pub mod bitset;
pub mod exec;
pub mod graph;
pub mod kernel;
pub mod param;
pub mod synthetic;
pub mod system;
pub mod world;

#[cfg(test)]
mod tests;

pub use access::Access;
pub use app::{App, PlanMode, Plugin, PluginCtx, Runner};
pub use exec::{Executor, RayonExecutor, Serial};
pub use graph::{
	LocalGraph, NodeDesc, PlanError, StagePlan, plan_federated, plan_federated_opts, plan_single,
	plan_single_opts,
};
pub use param::{Commands, In, InMut, InTake, Local, Out, Query, Res, ResMut};
pub use system::{ClosureSystem, ErasedSystem, IntoSystem};
pub use world::{Handoff, World};

//! Partial Rust port of the author's own engine (C++).
//!
//! `pz-entities`: the scheduler core (docs/design/ecs.md section 24). Entities and components
//! live in a plain `hecs::World`; this crate is the layer above it: systems whose access is declared by their
//! parameter types, plugins that register systems and resources into stages, the planner that orders systems by
//! declared access (a federated graph, one per plugin), the serial fast path, the pool that runs the plan's
//! chains side by side, and the commands applied at a boundary; exclusive systems, per-system state, run
//! conditions, and the clock with the fixed-step run loop. There is no world type of our own, no events, no states and no history.
//!
#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]

mod access;
mod app;
mod bitset;
mod chaos;
mod graph;
mod param;
mod plugin;
mod replace;
mod resources;
mod stage;
mod system;
mod time;
mod vanilla;

pub use hecs;

pub use crate::access::Access;
pub use crate::app::{App, Executor, HandoffStats, Runner};
pub use crate::chaos::{Chaos, Disorder, random_valid_order, shuffled_waves};
pub use crate::graph::{LocalGraph, NodeDesc, PlanError, StagePlan, Tasks, plan_federated};
pub use crate::param::{
	Commands, Filled, In, InitCx, Local, Out, ParamItem, Query, Res, ResMut, SystemIo, SystemParam,
};
pub use crate::plugin::{Condition, Plugin, PluginCtx, PluginKey, Stage, StageId, SystemBuilder};
pub use crate::resources::{Handoff, Resource, Resources};
pub use crate::system::{
	ClosureSystem, ErasedSystem, ExclusiveSystem, IntoSystem, SystemOutput, SystemParamFunction,
};
pub use crate::time::{DEFAULT_TICK_RATE, Frame, Stepping, Time};

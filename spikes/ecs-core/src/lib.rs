//! Rust port of eldritch engine (C++) by its author, Apache-2.0.
//!
//! Step SP of docs/design/ecs.md: a throwaway spike that ports the owner's archetype store (eldritch engine, C++,
//! Apache-2.0) and builds a minimal scheduler core, to be measured against `hecs`. Not the core (step K1 is).
//!
//! `unsafe` is allowed in `store` only (ecs.md 8.2); everything else is checked by the compiler.
#![deny(unsafe_code)]

pub mod sched;
pub mod store;

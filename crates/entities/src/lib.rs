//! Facade over the component store: spawn and despawn, typed queries, tags, event queues, deferred commands and
//! dirty flags. Nothing outside this crate uses the storage library directly.
//!
//! - [`Entities`] holds every entity. Each has a kind ([`EntityKind`]) and components. Spawn with a tuple:
//!   `entities.spawn::<ZombieKind, _>((Position { .. }, Health { .. }))`.
//! - [`Handle`] is a directory slot, a generation and a kind; it is what Lua and the network hold. It stays valid
//!   when the entity migrates to another shard ([`Entities::migrate`]), and a handle kept past its entity's life
//!   is an [`EntityError::Stale`], never a wrong or dangling entity. [`EntityId`] is the quick name of an entity
//!   inside one shard, for queries and deferred commands within a phase.
//! - [`Commands`] records structural changes during a phase; [`Entities::apply`] applies them at the boundary.
//! - [`EventQueue`] passes events from one phase to the next.
//! - [`DirtySets`] records which entities changed, per kind, for replication.
//!
//! The query language (`&T`, `&mut T`, tuples, [`With`], [`Without`], [`Satisfies`], [`Or`]) comes from the
//! storage library and is re-exported here. It is the one place the backend shows through.
//!
//! This crate has no game rules. It knows kinds, not what a zombie does.

mod bundle;
mod commands;
mod directory;
mod dirty;
mod error;
mod events;
mod handle;
mod kind;
mod shard;
mod store;

pub use bundle::{Bundle, MAX_BUNDLE_COMPONENTS};
pub use commands::Commands;
pub use directory::Location;
pub use dirty::{DirtySet, DirtySets, WorkerMarks};
pub use error::EntityError;
pub use events::EventQueue;
pub use handle::{EntityId, Handle, id_from_raw, id_to_raw};
pub use kind::{
	AnimalKind, EntityKind, GroundItemKind, KIND_COUNT, Kind, PerKind, PlayerKind, VehicleKind,
	WorldObjectKind, ZombieKind,
};
pub use shard::ShardId;
pub use store::{
	Component, ComponentRef, Entities, Entity, Or, Query, QueryBorrow, QueryMut, Satisfies, Tag,
	With, Without,
};

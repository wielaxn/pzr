//! Changing the world: the immediate [`WorldEditor`], the deferred [`WorldCommands`], the [`ChangeLog`] and the promotion of
//! objects to entities (`docs/design/world.md` section 2.4).
//!
//! The rules of what may be built or broken where belong to the domain crates; everything here is the machinery they use.
//!
//! - A phase reads the world through `&dyn WorldView` and records [`WorldEdit`]s in [`WorldCommands`]; the phase boundary applies
//!   them with [`EditableWorld::apply`].
//! - Code that holds the world exclusively uses [`WorldEditor`] (`WorldMap::editor`).
//! - Every edit makes its chunk dirty, raises the chunk's revision and the world's, and is logged in the [`ChangeLog`], which a
//!   consumer takes with [`EditableWorld::take_changes`].

mod changes;
mod commands;
mod editable;
mod editor;
mod entity;
mod error;
#[cfg(test)]
mod state_tests;
#[cfg(test)]
mod tests;

pub(crate) use changes::EditTrail;
pub use changes::{Change, ChangeKind, ChangeLog};
pub use commands::{AppliedEdits, ListPlace, RefusedEdit, RemovedObject, WorldCommands, WorldEdit};
pub use editable::EditableWorld;
pub use editor::WorldEditor;
pub use entity::{CurrentState, PlacedAt, entity_state_of};
pub use error::WorldEditError;

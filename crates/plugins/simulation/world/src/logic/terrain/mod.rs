//! What the world holds: chunks, squares, the objects on squares and the facts derived from them.
//!
//! A [`Chunk`] keeps one [`LevelSlab`] per level and one [`ObjectArena`] for the object lists of all its squares
//! (`docs/design/world.md` section 3.2). [`SquareFlags`] are worked out from a square's objects when the square is made or
//! edited, so readers do not look at sprite names again.

mod arena;
mod chunk;
mod edit;
mod element;
pub(crate) mod exterior;
mod flags;
#[cfg(test)]
mod model_tests;
mod objects;
mod promotion;
mod saved_floor_items;
mod slab;
mod store;

pub use arena::{ListRange, ObjectArena};
pub use chunk::{Chunk, ChunkOrigin, column_bit};
pub use element::{AttachedRun, Element};
pub use flags::SquareFlags;
pub use objects::{ObjectData, ObjectFlags};
pub use saved_floor_items::SavedFloorItem;
pub use slab::{LevelSlab, SQUARES_PER_LEVEL, square_index};
pub use store::ChunkStore;

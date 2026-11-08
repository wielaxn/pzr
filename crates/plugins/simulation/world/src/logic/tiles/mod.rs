//! The tile catalog and the facts read from tile definitions.

mod catalog;
mod facts;
mod walk_facts;

pub use catalog::TileCatalog;
pub use facts::{EdgeFacts, SpriteFacts};
pub use walk_facts::{EdgeWalk, StairsFacing, StairsPart, StairsTile, WalkFacts};

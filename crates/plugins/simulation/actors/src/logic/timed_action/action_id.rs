//! The name of an engine action.

/// Names one engine action of a game: the character's stack holds these, and the Lua's object for the action carries one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ActionId(pub u32);

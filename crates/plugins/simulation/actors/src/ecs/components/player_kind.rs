//! The marker of a player: zombies notice and follow the entities that carry it.

/// Marks an entity as a player. Every character made by [`new_character`](crate::new_character) carries it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PlayerKind;

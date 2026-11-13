//! The marker of a zombie: the Lua's cell lists the entities that carry it.

/// Marks an entity as a zombie. Every zombie the population makes carries it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ZombieKind;

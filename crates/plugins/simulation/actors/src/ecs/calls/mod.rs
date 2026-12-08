//! The questions the Lua API asks about one character, as functions over the parts of the character: the weapon level, the critical
//! chance, a jam check and the base speed. They are not systems (nothing runs them every tick); the Lua plugin and the headless host
//! call them with the parts they read from the entity.

pub mod combat;
pub mod danger;
pub mod death;
pub mod error;
pub mod movement;

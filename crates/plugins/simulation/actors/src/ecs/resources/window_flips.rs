//! The windows a character's state opened or shut in this update, for the Lua event that follows (spec world-interaction WI11).

use pz_entities::hecs::Entity;

/// The characters whose window state flipped a window since the Lua host last took the list. The animation plugin adds to it; the host fires the Lua
/// event `OnContainerUpdate` for each and empties it.
#[derive(Debug, Default)]
pub struct WindowFlips(pub Vec<Entity>);

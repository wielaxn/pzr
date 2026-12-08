//! The input recorder and its replay (task BUG-CONTAINER-LIST-4): a played session written as the events the interface and the game were given, frame by
//! frame, with the time of each frame, so that the same session can be played again without a window and watched for the loot page showing the wrong list.
//!
//! - [`recorder`]: what `pzr record` writes while the owner plays: the header, the start state of the cache folder, one line for each frame.
//! - [`recording`]: reading that file again.
//! - [`lua_access`]: reading the Lua's tables and objects from Rust; no Lua source is run by the recorder or the replay.
//! - [`observation`]: what is read from the Lua each frame (the player's place and facing, the page's list, the rule's list); the recorder and the replay read it
//!   at the same moment, so that a replay can be checked against the session frame by frame.
//! - [`stale`]: the watch that finds a list that stays wrong, with the frames before it.
//! - [`replay`]: the replay: the same events at the same frame times (or at a fixed step), in the menu's Lua and the game, with no window.

pub mod lua_access;
pub mod observation;
pub mod recorder;
pub mod recording;
pub mod replay;
pub mod stale;

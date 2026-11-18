//! The game session: what happens between a built world and the updates that run it, for a client and a server alike.
//!
//! A host (the client's window loop, a dedicated server's loop) builds the world, then asks for a [`Session`] over it: the world's terrain, the clock,
//! the characters, items, the zombie population (the zombies of the chunks round the player and nothing else of the zombies) and vision, the chunk window that follows the players, and the Lua events of an update in the measured order
//! (`OnTickEvenPaused` first, `OnTick` last; spec/sim/live-start.md LS21 to LS25). The host adds what only it has (the played character, the position
//! log, a net socket) through the hook of [`Session::start`], steps the session with [`run_frame`] (which carries the pause and the speed), and drops it
//! to tear the world down.
//!
//! Nothing here names a window, a renderer, a camera, an input device or an audio device.
//!
//! - [`types`]: [`SessionSetup`] and [`SessionRole`].
//! - [`logic`]: [`Session`] (the assembly of the app) and [`run_frame`].
//! - [`ecs`]: [`SessionPlugin`] with the system that keeps a chunk window loaded round every player that has a [`ChunkWindowWidth`].

pub mod ecs;
pub mod logic;
pub mod types;

pub use ecs::components::chunk_window_width::ChunkWindowWidth;
pub use ecs::plugin::SessionPlugin;
pub use ecs::resources::chunk_window_demand::ChunkWindowDemand;
pub use logic::frame::run_frame;
pub use logic::session::Session;
pub use types::session_role::SessionRole;
pub use types::session_setup::SessionSetup;
pub use types::session_zombies::SessionZombies;

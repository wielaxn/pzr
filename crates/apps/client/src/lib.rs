//! The client: a wrapper over the plugins. The window and its picture are `pz-render-window` (the frame runner, the scene
//! thread, the swapchain, the presentation systems), the view and its keys are `pz-camera`, the sound start-up is `pz-audio`'s. What is
//! here is what is the client's alone:
//!
//! - [`args`]: the command line (`clap`), turned into the plain options the plugins take.
//! - [`ecs`]: the client's own plugin, the one that notes the player's updates for the position log (`--position-log`).
//! - [`play`]: the game beside the window, a single-player world of its own or a session with a server.

pub mod args;
pub mod ecs;
pub mod logic;
pub mod play;
pub mod types;

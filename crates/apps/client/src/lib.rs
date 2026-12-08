//! The client: a wrapper over the plugins. The window and its picture are `pz-render-window` (the frame runner, the scene
//! thread, the swapchain, the presentation systems), the view and its keys are `pz-camera`, the sound start-up is `pz-audio`'s. What is
//! here is what is the client's alone:
//!
//! - [`args`]: the command line, turned into the plain options the plugins take; [`holder`]: the commands and options of ours behind the word `pzr` (`clap`).
//! - [`ecs`]: the client's own plugin, the one that notes the player's updates for the position log (`--position-log`).
//! - [`menu`]: the normal start, the main menu of the shipped interface Lua in the window.
//! - [`record`]: the input recorder (`pzr record`) and its replay (`pzr replay`).
//! - [`play`]: the game beside the window, a single-player world of its own or a session with a server.

pub mod args;
pub mod ecs;
pub mod holder;
pub mod logic;
pub mod menu;
pub mod play;
pub mod record;
pub mod types;

/// The process's allocator: the C library's, unless an `alloc-*` feature picked another (docs/performance/allocators.md).
// pzr:dev D415 the client can run on jemalloc, mimalloc or rpmalloc (Cargo features `alloc-*`) instead of the C library's allocator; the stock's Java heap has no counterpart, so this is a speed and memory choice of ours only
#[global_allocator]
static ALLOCATOR: pz_allocator::Chosen = pz_allocator::CHOSEN;

/// The memory allocator this build runs on (`glibc` unless a `alloc-*` feature picked another), for the probes' report lines.
pub fn allocator_name() -> &'static str {
	pz_allocator::name()
}

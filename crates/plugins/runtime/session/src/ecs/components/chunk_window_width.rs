//! How wide the chunk window kept loaded round a player is.

/// The width, in chunks, of the window of chunks kept loaded round the player this component is on (made odd when even). The host sets it when it adds
/// the player: a client from the size of its window (spec/sim/live-start.md LS8: `pz_world::grid_width_for_screen`); a dedicated server from the window
/// size the connection reported, or a default of its own (the server's rule for a remote player is not specified: question `sim.start.window.remote.001`).
/// A player without the component has no window kept for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChunkWindowWidth(pub i32);

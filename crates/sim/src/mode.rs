//! The mode a world runs in, which decides its tick rate.

use pz_core::{CLIENT_TICK_RATE, SERVER_TICK_RATE, TickRate};

/// Which loop a world stands for. The original runs two loops at different speeds, so the tick rate is a
/// property of the mode ([time and determinism](../../../docs/design/time-and-determinism.md), "Decision: a
/// tick rate per mode").
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SimMode {
	/// A dedicated server's world.
	Server,
	/// The simulation a client owns in a multiplayer game: its player and local state.
	Client,
	/// A single-player game: one process, stepped like a client.
	Solo,
}

impl SimMode {
	/// Ticks per wall-clock second in this mode: 10 for a server, 60 for a client or a solo game.
	pub const fn tick_rate(self) -> TickRate {
		match self {
			SimMode::Server => SERVER_TICK_RATE,
			SimMode::Client | SimMode::Solo => CLIENT_TICK_RATE,
		}
	}
}

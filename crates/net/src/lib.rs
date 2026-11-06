//! Network sessions compatible with the original's UDP protocol (roadmap steps 7.1 to 7.3).
//!
//! Everything except [`socket`] is a pure state machine: datagrams and a clock go in, datagrams and events come
//! out. Nothing here reads a clock or touches a socket, so a test replays recorded traffic with recorded times.
//!
//! - [`transport`]: RakNet protocol 6 on top of `pz-protocol`: the offline and connected handshake, reliable and
//!   ordered delivery, split messages, acknowledgements, resends, pings and the silence timeout
//!   (`spec/protocol/raknet-transport.md`, `checksum-and-loss.md`). [`transport::Connection`] knows nothing about
//!   which side it is on; the client handshake is [`transport::ClientTransport`].
//! - [`session`]: the client side of the login exchange and the first seconds in the world as a [`ClientSession`]
//!   with a typed event stream (`spec/protocol/login-handshake.md`).
//! - [`server`]: the server role (roadmap step 7.2): [`transport::ServerTransport`] answers the offline handshake and
//!   keeps one [`transport::Connection`] per client; a [`ServerSession`] per client runs the server half of the
//!   login script and the first minutes in the world; [`Server`] ties them together.
//! - [`replay_content`]: the REPLAY STUB. What the server sends that comes from a world is played back from recorded
//!   stock-server traffic. There is no world and no simulation behind it yet.
//! - [`socket`]: the one place that touches `std::net::UdpSocket`, for the client and the server loops.

pub mod clock;
pub mod replay_content;
pub mod server;
pub mod session;
pub mod socket;
pub mod transport;

pub use clock::Millis;
pub use replay_content::ReplayContent;
pub use server::{
	Server, ServerContent, ServerEvent, ServerEventKind, ServerOptions, ServerPhase, ServerSession,
	ServerStats,
};
pub use session::{
	CharacterSpec, ClientSession, Phase, ReceivedPacket, SessionConfig, SessionEvent,
};
pub use transport::{
	ClientTransport, Connection, Delivery, ServerTransport, Settings, TransportEvent,
};

//! The net plugin: the vanilla-compatible side of the network (design: `docs/design/ecs.md` section 39).
//!
//! Clients speak the original's RakNet-based protocol; the plugin answers it, so a stock client can log in to a server built on the
//! scheduler. The owner's own networking plugin is not part of this crate.
//!
//! - [`logic`]: the RakNet transport as a state machine ([`logic::transport`]), the client's login script ([`logic::client_session`]),
//!   the server's script as rules over a session's components ([`logic::script`]), the cadence of the repeating packets, and how content
//!   is cut into packets. Shared with the server and the client.
//! - [`types`]: plain data: time, options, events, the content seam, the replies a session wants made.
//! - [`backend`]: the UDP socket and the recorded content of the replay stub.
//! - [`ecs`]: [`NetPlugin`], the session components, the resources and handoffs, and the pump as single-purpose systems in the `Net`
//!   stage: `read_socket`, `feed_link`, `take_link_events`, `open_sessions`, `decode_packets`, `count_received_packets`,
//!   `handle_client_packets`, `raise_periodic`, `build_content`, `build_periodic`, `encode_packets`, `count_sent_packets`,
//!   `send_packets`, `close_sessions`, `step_link`, `collect_datagrams`, `write_socket`.

pub mod backend;
pub mod ecs;
pub mod logic;
pub mod types;

pub use backend::host_files::{EventLog, ReportFile};
pub use backend::json_report;
pub use backend::replay_content::{self, ReplayContent};
pub use backend::socket;
pub use backend::udp_client::UdpClient;
pub use ecs::host::ServerHost;
pub use ecs::plugin::NetPlugin;
pub use logic::client_session::{
	self as session, CharacterSpec, ClientSession, Phase, PlayerReport, ReceivedPacket,
	SessionConfig, SessionEvent,
};
pub use logic::transport::{
	self, ClientTransport, Connection, Delivery, ServerTransport, Settings, TransportEvent,
};
pub use types::account_book::AccountBook;
pub use types::clock::Millis;
pub use types::content::{ContentPacket, ServerContent};
pub use types::events::{LeftReason, ServerEvent, ServerEventKind, ServerPhase, ServerStats};
pub use types::options::{MissingChunk, ServerOptions};
pub use types::refusal::Refusal;

/// The names the `server` module had, for tests and tools that name them.
pub mod server {
	pub use crate::types::content::{ContentPacket, ServerContent};
	pub use crate::types::events::{
		LeftReason, ServerEvent, ServerEventKind, ServerPhase, ServerStats,
	};
	pub use crate::types::options::{MissingChunk, ServerOptions};
}

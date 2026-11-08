//! The transport layer: RakNet protocol 6 over UDP, as a state machine that reads no clock and touches no socket.
//!
//! - [`Connection`]: reliability, ordering, splitting, acknowledgements, resends, pings and timeouts for one peer.
//!   It is the same for a client and a server.
//! - [`ClientTransport`]: the client's offline and connected handshake around a [`Connection`].
//! - [`ServerTransport`]: the server's offline responder and one [`Connection`] per client address.
//! - [`Delivery`]: how a message is sent.
//! - [`Settings`]: every timer and size, with its source.
//!
//! Inputs: received datagrams and `now`. Outputs: datagrams to send (`pop_datagram`) and events (`pop_event`).
//! `next_wake` says when `update` next has work, so a socket loop can sleep.

pub mod client;
pub mod connection;
pub mod delivery;
pub mod incoming;
pub mod ordering;
pub mod outgoing;
pub mod server;
pub mod settings;

pub use client::{ClientTransport, ClientTransportConfig, ConnectFailure, TransportEvent};
pub use connection::{Connection, ConnectionEvent, ConnectionStats};
pub use delivery::Delivery;
pub use server::{PeerEvent, ServerTransport, ServerTransportConfig};
pub use settings::Settings;

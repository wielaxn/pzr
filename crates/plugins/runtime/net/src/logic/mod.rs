//! The rules of the net plugin as plain code: the RakNet transport, the client's login script, the server's script as rules over a
//! session's components, the cadence of the packets the server repeats, and how content is cut into packets. Nothing here owns the
//! state of a run; the systems in `ecs/` hold it.

pub mod admission;
pub mod changes;
pub mod client_session;
pub mod content_packets;
pub mod encode;
pub mod schedule;
pub mod script;
pub mod transport;

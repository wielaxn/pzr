//! Game packets: the 0x86 envelope, packet types and the per-type message codecs (specs `game-packet-envelope.md`,
//! `login-handshake.md`, `packets-first-set.md`; ledger rows `net.envelope.001`, `net.ids.001`, `net.packet.*`).
//!
//! - [`envelope`]: split a reassembled payload into type id and body, and build one.
//! - [`packet_info`]: default reliability, channel and priority of each of the 303 type ids.
//! - [`message`]: the decoded message of each (direction, type id) the spec covers.
//! - [`packet`]: decode a body into a message plus an undecoded tail, or keep it raw; encode it back byte for byte.

pub mod direction;
pub mod envelope;
pub mod message;
pub mod packet;
pub mod packet_info;
mod packet_table;

pub use direction::Direction;
pub use envelope::{Envelope, build_envelope, split_envelope};
pub use message::Message;
pub use packet::{DecodeStatus, Packet};
pub use packet_info::{PacketInfo, Priority, packet_info};

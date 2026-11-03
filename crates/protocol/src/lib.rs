//! The vanilla wire protocol: packet types and codecs, handshake and version checks. Pure data, no I/O.
//!
//! Pure functions on byte slices. Decoding never panics; truncated or garbage input returns a [`ProtocolError`] or,
//! for game packets, stays undecoded so that no byte is lost.
//!
//! - [`raknet`]: the transport layer, RakNet protocol 6 datagrams, frames, acknowledgements, split messages and
//!   the connection-level messages (`spec/protocol/raknet-transport.md`).
//! - [`game`]: the 0x86 envelope, the packet table and the message of each type (`game-packet-envelope.md`,
//!   `login-handshake.md`, `packets-first-set.md`).
//! - [`messages`]: the packet body codecs.
//! - [`fields`]: field formats shared by packets: boolean byte, Lua table forms, role, object reference.
//! - [`streams`]: data that spans many packets: the connection-details download and map chunk downloads.
//! - [`Reader`] and [`Writer`]: the primitive field formats (big endian numbers, length-prefixed strings).
//!
//! The password hash (bcrypt) and sockets belong to `pz-net`.

pub mod error;
pub mod fields;
pub mod game;
pub mod messages;
pub mod raknet;
pub mod reader;
pub mod streams;
pub mod writer;

pub use error::{ProtocolError, Result};
pub use game::{
    DecodeStatus, Direction, Envelope, Message, Packet, PacketInfo, Priority, build_envelope,
    packet_info, split_envelope,
};
pub use raknet::{
    AckDatagram, AckRecord, Address, ConnectionMessage, DataDatagram, Datagram, Frame,
    OfflineFields, OfflineMessage, OrderingInfo, Reassembler, Reliability, SplitInfo,
};
pub use reader::Reader;
pub use writer::Writer;

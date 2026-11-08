//! The transport layer: RakNet protocol 6 datagrams (spec `raknet-transport.md`, ledger rows `net.transport.*`).
//!
//! - [`datagram`]: the first-byte classes and the datagram enum, decoded and re-encoded byte for byte (T1, T5).
//! - [`frame`]: reliability types, frames and split fields (T6 to T8).
//! - [`ack`]: acknowledgement and negative acknowledgement ranges (T9).
//! - [`offline`]: the offline handshake messages (T1, T2).
//! - [`connection`]: connection-level messages carried in frames (T4).
//! - [`address`]: the 7-byte address form (T3).
//! - [`reassembly`]: joining split pieces back into messages (T8.3).
//!
//! Everything works on byte slices; sending, timers and resends belong to `pz-net`.

pub mod ack;
pub mod address;
pub mod connection;
pub mod datagram;
pub mod frame;
pub mod offline;
pub mod reassembly;

pub use ack::{AckDatagram, AckRecord};
pub use address::Address;
pub use connection::ConnectionMessage;
pub use datagram::{DataDatagram, Datagram};
pub use frame::{Frame, OrderingInfo, Reliability, SplitInfo};
pub use offline::{OfflineFields, OfflineMessage};
pub use reassembly::Reassembler;

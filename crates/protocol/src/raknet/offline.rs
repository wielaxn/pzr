//! Offline handshake messages (spec T1, T2): sent before a connection exists, each starting with an id byte and
//! (except request 1's padding) a fixed magic.

use crate::error::{ProtocolError, Result};
use crate::raknet::address::Address;
use crate::reader::Reader;
use crate::writer::Writer;

/// The 16 bytes that follow the id byte of every offline message (spec T1).
pub const OFFLINE_MAGIC: [u8; 16] = [
    0x00, 0xff, 0xff, 0x00, 0xfe, 0xfe, 0xfe, 0xfe, 0xfd, 0xfd, 0xfd, 0xfd, 0x12, 0x34, 0x56, 0x78,
];

/// Unconnected ping (spec T1.1).
pub const UNCONNECTED_PING: u8 = 0x01;
/// Unconnected ping to open connections (spec T1.1).
pub const UNCONNECTED_PING_OPEN: u8 = 0x02;
/// Open connection request 1 (spec T1.2).
pub const OPEN_REQUEST_1: u8 = 0x05;
/// Open connection reply 1 (spec T1.3).
pub const OPEN_REPLY_1: u8 = 0x06;
/// Open connection request 2 (spec T1.4).
pub const OPEN_REQUEST_2: u8 = 0x07;
/// Open connection reply 2 (spec T1.5).
pub const OPEN_REPLY_2: u8 = 0x08;
/// Incompatible protocol version (spec T1.6).
pub const INCOMPATIBLE_PROTOCOL: u8 = 0x19;
/// Unconnected pong (spec T1.7).
pub const UNCONNECTED_PONG: u8 = 0x1C;

/// The transport protocol version both sides speak (spec T2.1).
pub const PROTOCOL_VERSION: u8 = 6;
/// IP and UDP header bytes: request 1 is padded so the whole UDP payload is `MTU - 28` bytes (spec T2.1).
pub const UDP_HEADER_BYTES: usize = 28;
/// MTU the stock client announces and the server accepts (spec T2.1).
pub const STANDARD_MTU: u16 = 1492;

/// An offline message as received: the id byte and everything after it. Kept raw so every message re-encodes
/// exactly; [`OfflineMessage::fields`] gives the named view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfflineMessage {
    /// The first byte.
    pub id: u8,
    /// All bytes after the id byte.
    pub body: Vec<u8>,
}

/// The named fields of an offline message (spec T2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OfflineFields {
    /// Id 0x01 or 0x02: time, then magic, then the client's GUID (spec T1.1).
    Ping {
        /// True for 0x02 (ping to open connections).
        open_connections_only: bool,
        /// Sender clock, milliseconds.
        time: u64,
        /// Sender GUID.
        client_guid: u64,
    },
    /// Id 0x05: protocol byte and zero padding; the padding length announces the MTU (spec T2.1).
    OpenRequest1 {
        /// Transport protocol version.
        protocol: u8,
        /// MTU announced by the datagram length.
        mtu: u16,
    },
    /// Id 0x06 (spec T2.2).
    OpenReply1 {
        /// Server GUID.
        server_guid: u64,
        /// Security flag, 0 in every observed reply.
        security: u8,
        /// MTU echoed from the request.
        mtu: u16,
    },
    /// Id 0x07 (spec T2.3).
    OpenRequest2 {
        /// The server address the client dialled.
        server_address: Address,
        /// MTU chosen.
        mtu: u16,
        /// Client GUID.
        client_guid: u64,
    },
    /// Id 0x08 (spec T2.4).
    OpenReply2 {
        /// Server GUID.
        server_guid: u64,
        /// The client address as the server sees it.
        client_address: Address,
        /// MTU agreed.
        mtu: u16,
        /// Security flag, 0 in every observed reply.
        security: u8,
    },
    /// Id 0x19: protocol version the server accepts, magic, server GUID (spec T2.5).
    IncompatibleProtocol {
        /// The version the server accepts.
        protocol: u8,
        /// Server GUID.
        server_guid: u64,
    },
    /// Id 0x1C: echoed ping time, server GUID, magic (spec T1.7).
    Pong {
        /// Time from the ping.
        time: u64,
        /// Server GUID.
        server_guid: u64,
    },
}

impl OfflineMessage {
    /// True for the first bytes of offline messages.
    pub fn is_offline_id(first_byte: u8) -> bool {
        matches!(
            first_byte,
            UNCONNECTED_PING
                | UNCONNECTED_PING_OPEN
                | OPEN_REQUEST_1
                | OPEN_REPLY_1
                | OPEN_REQUEST_2
                | OPEN_REPLY_2
                | INCOMPATIBLE_PROTOCOL
                | UNCONNECTED_PONG
        )
    }

    /// Splits a datagram into id and body. The caller has checked [`Self::is_offline_id`].
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        let mut r = Reader::new(bytes);
        let id = r.u8()?;
        Ok(Self {
            id,
            body: r.rest().to_vec(),
        })
    }

    /// Writes the id byte and body.
    pub fn write(&self, w: &mut Writer) {
        w.u8(self.id);
        w.bytes(&self.body);
    }

    /// The named view of the message. Fails when the magic is missing or the length does not fit the message.
    pub fn fields(&self) -> Result<OfflineFields> {
        let mut r = Reader::new(&self.body);
        match self.id {
            UNCONNECTED_PING | UNCONNECTED_PING_OPEN => {
                let time = r.u64()?;
                read_magic(&mut r)?;
                let client_guid = r.u64()?;
                r.finish()?;
                Ok(OfflineFields::Ping {
                    open_connections_only: self.id == UNCONNECTED_PING_OPEN,
                    time,
                    client_guid,
                })
            }
            OPEN_REQUEST_1 => {
                read_magic(&mut r)?;
                let protocol = r.u8()?;
                let datagram_bytes = 1 + self.body.len();
                let mtu = u16::try_from(datagram_bytes + UDP_HEADER_BYTES)
                    .map_err(|_| ProtocolError::InvalidValue("request 1 longer than any MTU"))?;
                Ok(OfflineFields::OpenRequest1 { protocol, mtu })
            }
            OPEN_REPLY_1 => {
                read_magic(&mut r)?;
                let fields = OfflineFields::OpenReply1 {
                    server_guid: r.u64()?,
                    security: r.u8()?,
                    mtu: r.u16()?,
                };
                r.finish()?;
                Ok(fields)
            }
            OPEN_REQUEST_2 => {
                read_magic(&mut r)?;
                let fields = OfflineFields::OpenRequest2 {
                    server_address: Address::read(&mut r)?,
                    mtu: r.u16()?,
                    client_guid: r.u64()?,
                };
                r.finish()?;
                Ok(fields)
            }
            OPEN_REPLY_2 => {
                read_magic(&mut r)?;
                let fields = OfflineFields::OpenReply2 {
                    server_guid: r.u64()?,
                    client_address: Address::read(&mut r)?,
                    mtu: r.u16()?,
                    security: r.u8()?,
                };
                r.finish()?;
                Ok(fields)
            }
            INCOMPATIBLE_PROTOCOL => {
                let protocol = r.u8()?;
                read_magic(&mut r)?;
                let server_guid = r.u64()?;
                r.finish()?;
                Ok(OfflineFields::IncompatibleProtocol {
                    protocol,
                    server_guid,
                })
            }
            UNCONNECTED_PONG => {
                let time = r.u64()?;
                let server_guid = r.u64()?;
                read_magic(&mut r)?;
                r.finish()?;
                Ok(OfflineFields::Pong { time, server_guid })
            }
            other => Err(ProtocolError::UnsupportedVariant {
                what: "offline message id",
                value: u32::from(other),
            }),
        }
    }
}

impl OfflineFields {
    /// Builds the message. Request 1 is padded with zeros to the announced MTU (spec T2.1).
    pub fn to_message(&self) -> Result<OfflineMessage> {
        let mut w = Writer::new();
        let id = match self {
            Self::Ping {
                open_connections_only,
                time,
                client_guid,
            } => {
                w.u64(*time);
                w.bytes(&OFFLINE_MAGIC);
                w.u64(*client_guid);
                if *open_connections_only {
                    UNCONNECTED_PING_OPEN
                } else {
                    UNCONNECTED_PING
                }
            }
            Self::OpenRequest1 { protocol, mtu } => {
                w.bytes(&OFFLINE_MAGIC);
                w.u8(*protocol);
                w.bytes(&request_1_padding(*mtu)?);
                OPEN_REQUEST_1
            }
            Self::OpenReply1 {
                server_guid,
                security,
                mtu,
            } => {
                w.bytes(&OFFLINE_MAGIC);
                w.u64(*server_guid);
                w.u8(*security);
                w.u16(*mtu);
                OPEN_REPLY_1
            }
            Self::OpenRequest2 {
                server_address,
                mtu,
                client_guid,
            } => {
                w.bytes(&OFFLINE_MAGIC);
                server_address.write(&mut w);
                w.u16(*mtu);
                w.u64(*client_guid);
                OPEN_REQUEST_2
            }
            Self::OpenReply2 {
                server_guid,
                client_address,
                mtu,
                security,
            } => {
                w.bytes(&OFFLINE_MAGIC);
                w.u64(*server_guid);
                client_address.write(&mut w);
                w.u16(*mtu);
                w.u8(*security);
                OPEN_REPLY_2
            }
            Self::IncompatibleProtocol {
                protocol,
                server_guid,
            } => {
                w.u8(*protocol);
                w.bytes(&OFFLINE_MAGIC);
                w.u64(*server_guid);
                INCOMPATIBLE_PROTOCOL
            }
            Self::Pong { time, server_guid } => {
                w.u64(*time);
                w.u64(*server_guid);
                w.bytes(&OFFLINE_MAGIC);
                UNCONNECTED_PONG
            }
        };
        Ok(OfflineMessage {
            id,
            body: w.finish()?,
        })
    }
}

fn read_magic(r: &mut Reader) -> Result<()> {
    if r.take(OFFLINE_MAGIC.len())? == OFFLINE_MAGIC {
        Ok(())
    } else {
        Err(ProtocolError::InvalidValue("offline magic"))
    }
}

/// Zero bytes that bring request 1 to `MTU - 28` bytes in all (id byte, magic and protocol byte included).
fn request_1_padding(mtu: u16) -> Result<Vec<u8>> {
    let fixed_bytes = 1 + OFFLINE_MAGIC.len() + 1;
    let datagram_bytes = usize::from(mtu)
        .checked_sub(UDP_HEADER_BYTES)
        .ok_or(ProtocolError::InvalidValue("MTU below the UDP headers"))?;
    let padding = datagram_bytes
        .checked_sub(fixed_bytes)
        .ok_or(ProtocolError::InvalidValue("MTU too small for request 1"))?;
    Ok(vec![0; padding])
}

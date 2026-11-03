//! Connection-level messages carried in frames (spec T4): the connected handshake and the keep-alive pings. Their
//! first byte is below 0x86; game packets start with 0x86.

use crate::error::{ProtocolError, Result};
use crate::raknet::address::Address;
use crate::reader::Reader;
use crate::writer::Writer;

/// Connected ping (spec T4.4).
pub const CONNECTED_PING: u8 = 0x00;
/// Connected pong (spec T4.5).
pub const CONNECTED_PONG: u8 = 0x03;
/// Connection request (spec T4.1).
pub const CONNECTION_REQUEST: u8 = 0x09;
/// Connection accepted (spec T4.2).
pub const CONNECTION_ACCEPTED: u8 = 0x10;
/// New incoming connection (spec T4.3).
pub const NEW_INCOMING_CONNECTION: u8 = 0x13;
/// No free incoming connections.
pub const NO_FREE_CONNECTIONS: u8 = 0x14;
/// Disconnect notification (spec T4.6).
pub const DISCONNECT_NOTIFICATION: u8 = 0x15;

/// How many internal addresses the accepted and new-connection messages list (spec T4.2, T4.3).
pub const INTERNAL_ADDRESS_COUNT: usize = 10;

/// A connection-level message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConnectionMessage {
    /// 0x00, either direction.
    Ping {
        /// Sender clock, milliseconds.
        time: u64,
    },
    /// 0x03, either direction.
    Pong {
        /// Time from the ping being answered.
        ping_time: u64,
        /// Sender clock when answering.
        pong_time: u64,
    },
    /// 0x09, client to server.
    Request {
        /// Client GUID.
        guid: u64,
        /// Client clock.
        time: u64,
        /// Security byte, 0.
        security: u8,
    },
    /// 0x10, server to client.
    Accepted {
        /// The client address as the server sees it.
        client_address: Address,
        /// System index, 0.
        system_index: u16,
        /// The server's own interface addresses.
        internal_addresses: [Address; INTERNAL_ADDRESS_COUNT],
        /// The time from the request.
        request_time: u64,
        /// Server clock.
        server_time: u64,
    },
    /// 0x13, client to server.
    NewIncomingConnection {
        /// The server address.
        server_address: Address,
        /// The client's interface addresses.
        internal_addresses: [Address; INTERNAL_ADDRESS_COUNT],
        /// Echo of the accepted message's server time.
        server_time: u64,
        /// Client clock.
        client_time: u64,
    },
    /// 0x14.
    NoFreeConnections,
    /// 0x15, server to client (sent after a refusal).
    DisconnectNotification,
}

impl ConnectionMessage {
    /// Decodes a reassembled message whose first byte is below 0x86. Unknown ids and extra bytes are errors.
    pub fn decode(payload: &[u8]) -> Result<Self> {
        let mut r = Reader::new(payload);
        let message = match r.u8()? {
            CONNECTED_PING => Self::Ping { time: r.u64()? },
            CONNECTED_PONG => Self::Pong {
                ping_time: r.u64()?,
                pong_time: r.u64()?,
            },
            CONNECTION_REQUEST => Self::Request {
                guid: r.u64()?,
                time: r.u64()?,
                security: r.u8()?,
            },
            CONNECTION_ACCEPTED => Self::Accepted {
                client_address: Address::read(&mut r)?,
                system_index: r.u16()?,
                internal_addresses: read_internal_addresses(&mut r)?,
                request_time: r.u64()?,
                server_time: r.u64()?,
            },
            NEW_INCOMING_CONNECTION => Self::NewIncomingConnection {
                server_address: Address::read(&mut r)?,
                internal_addresses: read_internal_addresses(&mut r)?,
                server_time: r.u64()?,
                client_time: r.u64()?,
            },
            NO_FREE_CONNECTIONS => Self::NoFreeConnections,
            DISCONNECT_NOTIFICATION => Self::DisconnectNotification,
            other => {
                return Err(ProtocolError::UnsupportedVariant {
                    what: "connection message id",
                    value: u32::from(other),
                });
            }
        };
        r.finish()?;
        Ok(message)
    }

    /// Encodes the message to the exact bytes it was decoded from.
    pub fn encode(&self) -> Result<Vec<u8>> {
        let mut w = Writer::new();
        match self {
            Self::Ping { time } => {
                w.u8(CONNECTED_PING);
                w.u64(*time);
            }
            Self::Pong {
                ping_time,
                pong_time,
            } => {
                w.u8(CONNECTED_PONG);
                w.u64(*ping_time);
                w.u64(*pong_time);
            }
            Self::Request {
                guid,
                time,
                security,
            } => {
                w.u8(CONNECTION_REQUEST);
                w.u64(*guid);
                w.u64(*time);
                w.u8(*security);
            }
            Self::Accepted {
                client_address,
                system_index,
                internal_addresses,
                request_time,
                server_time,
            } => {
                w.u8(CONNECTION_ACCEPTED);
                client_address.write(&mut w);
                w.u16(*system_index);
                write_internal_addresses(&mut w, internal_addresses);
                w.u64(*request_time);
                w.u64(*server_time);
            }
            Self::NewIncomingConnection {
                server_address,
                internal_addresses,
                server_time,
                client_time,
            } => {
                w.u8(NEW_INCOMING_CONNECTION);
                server_address.write(&mut w);
                write_internal_addresses(&mut w, internal_addresses);
                w.u64(*server_time);
                w.u64(*client_time);
            }
            Self::NoFreeConnections => w.u8(NO_FREE_CONNECTIONS),
            Self::DisconnectNotification => w.u8(DISCONNECT_NOTIFICATION),
        }
        w.finish()
    }
}

fn read_internal_addresses(r: &mut Reader) -> Result<[Address; INTERNAL_ADDRESS_COUNT]> {
    let addresses = r.list(INTERNAL_ADDRESS_COUNT, Address::read)?;
    addresses
        .try_into()
        .map_err(|_| ProtocolError::InvalidValue("internal address count"))
}

fn write_internal_addresses(w: &mut Writer, addresses: &[Address; INTERNAL_ADDRESS_COUNT]) {
    for address in addresses {
        address.write(w);
    }
}

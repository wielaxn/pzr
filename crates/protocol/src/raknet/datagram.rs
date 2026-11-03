//! Datagram classes by first byte and data datagrams (spec T1, T5).

use crate::error::{ProtocolError, Result};
use crate::raknet::ack::AckDatagram;
use crate::raknet::frame::Frame;
use crate::raknet::offline::OfflineMessage;
use crate::reader::Reader;
use crate::writer::Writer;

/// Set in the first byte of every connected datagram (spec T5.1).
pub const FLAG_VALID: u8 = 0x80;
/// Set in acknowledgements (spec T1.9).
pub const FLAG_ACK: u8 = 0x40;
/// Set in negative acknowledgements (spec T1.10).
pub const FLAG_NAK: u8 = 0x20;
/// First byte the stock peers send on data datagrams: valid plus the always-set bit 0x04 (spec T5.1). The other
/// value seen, 0x8C, only adds "more data waits"; receivers ignore the difference.
pub const DATA_HEADER: u8 = 0x84;

/// One UDP payload, classified by its first byte (spec T1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Datagram {
    /// An offline handshake message (ping, open connection requests and replies, pong).
    Offline(OfflineMessage),
    /// An acknowledgement or negative acknowledgement.
    Ack(AckDatagram),
    /// A data datagram with frames.
    Data(DataDatagram),
}

/// A data datagram: header byte, 24-bit number, frames (spec T5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataDatagram {
    /// The first byte as received; [`DATA_HEADER`] for new datagrams.
    pub header: u8,
    /// Datagram number, +1 per datagram from 0, 24 bits (spec T5.2).
    pub number: u32,
    /// The frames, back to back (spec T5.3).
    pub frames: Vec<Frame>,
}

impl Datagram {
    /// Decodes one UDP payload. Input that matches no class, or is cut short, is an error.
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        let first = *bytes.first().ok_or(ProtocolError::Truncated {
            needed: 1,
            available: 0,
        })?;
        if OfflineMessage::is_offline_id(first) {
            return Ok(Self::Offline(OfflineMessage::decode(bytes)?));
        }
        if first & FLAG_VALID == 0 {
            return Err(ProtocolError::InvalidValue("unknown datagram first byte"));
        }
        if first & (FLAG_ACK | FLAG_NAK) != 0 {
            return Ok(Self::Ack(AckDatagram::read(&mut Reader::new(bytes))?));
        }
        Ok(Self::Data(DataDatagram::decode(bytes)?))
    }

    /// Encodes the datagram to the exact bytes it was decoded from.
    pub fn encode(&self) -> Result<Vec<u8>> {
        let mut w = Writer::new();
        match self {
            Self::Offline(message) => message.write(&mut w),
            Self::Ack(ack) => ack.write(&mut w),
            Self::Data(data) => data.write(&mut w),
        }
        w.finish()
    }
}

impl DataDatagram {
    /// A new data datagram with the stock header byte.
    pub fn new(number: u32, frames: Vec<Frame>) -> Self {
        Self {
            header: DATA_HEADER,
            number,
            frames,
        }
    }

    fn decode(bytes: &[u8]) -> Result<Self> {
        let mut r = Reader::new(bytes);
        let header = r.u8()?;
        let number = r.u24_le()?;
        let mut frames = Vec::new();
        while r.remaining() > 0 {
            frames.push(Frame::read(&mut r)?);
        }
        Ok(Self {
            header,
            number,
            frames,
        })
    }

    fn write(&self, w: &mut Writer) {
        w.u8(self.header);
        w.u24_le(self.number);
        for frame in &self.frames {
            frame.write(w);
        }
    }
}

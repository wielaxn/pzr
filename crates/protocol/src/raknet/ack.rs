//! Acknowledgements and negative acknowledgements (spec T9): lists of datagram-number ranges.

use crate::error::{ProtocolError, Result};
use crate::reader::Reader;
use crate::writer::Writer;

/// First byte of an acknowledgement datagram (spec T1.9).
pub const ACK_HEADER: u8 = 0xC0;
/// First byte of a negative acknowledgement datagram (spec T1.10).
pub const NAK_HEADER: u8 = 0xA0;

const RECORD_RANGE: u8 = 0;
const RECORD_SINGLE: u8 = 1;

/// One record: a single datagram number or an inclusive range (spec T9.3). The two forms are kept apart because a
/// range may cover one number and still re-encode as a range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AckRecord {
    /// One datagram number.
    Single(u32),
    /// First and last datagram number, both included.
    Range(u32, u32),
}

/// An acknowledgement or negative acknowledgement datagram.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AckDatagram {
    /// [`ACK_HEADER`] or [`NAK_HEADER`] (other flag bits are kept as received).
    pub header: u8,
    /// The records in wire order.
    pub records: Vec<AckRecord>,
}

impl AckDatagram {
    /// An acknowledgement of the given records.
    pub fn acknowledgement(records: Vec<AckRecord>) -> Self {
        Self {
            header: ACK_HEADER,
            records,
        }
    }

    /// A negative acknowledgement of the given records.
    pub fn negative(records: Vec<AckRecord>) -> Self {
        Self {
            header: NAK_HEADER,
            records,
        }
    }

    /// True when the datagram reports missing numbers instead of received ones.
    pub fn is_negative(&self) -> bool {
        self.header & crate::raknet::datagram::FLAG_NAK != 0
    }

    /// Every datagram number the records cover, in order. Ranges that run backwards cover nothing.
    pub fn numbers(&self) -> impl Iterator<Item = u32> + '_ {
        self.records.iter().flat_map(|record| match *record {
            AckRecord::Single(n) => n..=n,
            AckRecord::Range(first, last) => first..=last,
        })
    }

    /// Reads the datagram, first byte included.
    pub fn read(r: &mut Reader) -> Result<Self> {
        let header = r.u8()?;
        let count = usize::from(r.u16()?);
        let records = r.list(count, AckRecord::read)?;
        r.finish()?;
        Ok(Self { header, records })
    }

    /// Writes the datagram, first byte included.
    pub fn write(&self, w: &mut Writer) {
        w.u8(self.header);
        w.count_u16(self.records.len(), "acknowledgement records");
        for record in &self.records {
            record.write(w);
        }
    }
}

impl AckRecord {
    fn read(r: &mut Reader) -> Result<Self> {
        match r.u8()? {
            RECORD_SINGLE => Ok(Self::Single(r.u24_le()?)),
            RECORD_RANGE => Ok(Self::Range(r.u24_le()?, r.u24_le()?)),
            _ => Err(ProtocolError::InvalidValue("acknowledgement record flag")),
        }
    }

    fn write(&self, w: &mut Writer) {
        match *self {
            Self::Single(n) => {
                w.u8(RECORD_SINGLE);
                w.u24_le(n);
            }
            Self::Range(first, last) => {
                w.u8(RECORD_RANGE);
                w.u24_le(first);
                w.u24_le(last);
            }
        }
    }
}

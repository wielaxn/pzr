//! Frames inside data datagrams (spec T6 to T8): reliability types, indices, split fields and the payload.

use crate::error::{ProtocolError, Result};
use crate::reader::Reader;
use crate::writer::Writer;

/// Payload bytes of one split piece (spec T8.1, at MTU 1,492).
pub const SPLIT_PIECE_BYTES: usize = 1432;

const RELIABILITY_SHIFT: u8 = 5;
const SPLIT_FLAG: u8 = 0x10;
const RESERVED_FLAG_BITS: u8 = 0x0F;
const BITS_PER_BYTE: usize = 8;

/// How a frame is delivered (spec T7). The numbers are the wire values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reliability {
    /// 0: no index, no resend.
    Unreliable = 0,
    /// 1: sequence and ordering index; layout from public docs only (T7.2).
    UnreliableSequenced = 1,
    /// 2: reliable index, acknowledged.
    Reliable = 2,
    /// 3: reliable index plus ordering index and channel.
    ReliableOrdered = 3,
    /// 4: public docs only (T7.5).
    ReliableSequenced = 4,
    /// 5: unreliable with delivery receipt; never on the wire (T7.6).
    UnreliableWithReceipt = 5,
    /// 6: reliable with delivery receipt (T7.6).
    ReliableWithReceipt = 6,
    /// 7: reliable ordered with delivery receipt (T7.6).
    ReliableOrderedWithReceipt = 7,
}

impl Reliability {
    /// The type for the three flag bits of a frame.
    pub fn from_bits(bits: u8) -> Self {
        match bits & 0b111 {
            0 => Self::Unreliable,
            1 => Self::UnreliableSequenced,
            2 => Self::Reliable,
            3 => Self::ReliableOrdered,
            4 => Self::ReliableSequenced,
            5 => Self::UnreliableWithReceipt,
            6 => Self::ReliableWithReceipt,
            _ => Self::ReliableOrderedWithReceipt,
        }
    }

    /// Types 2, 3, 4, 6 and 7 carry a reliable index (spec T6.3).
    pub fn has_reliable_index(self) -> bool {
        matches!(
            self,
            Self::Reliable
                | Self::ReliableOrdered
                | Self::ReliableSequenced
                | Self::ReliableWithReceipt
                | Self::ReliableOrderedWithReceipt
        )
    }

    /// Types 1 and 4 carry a sequence index (spec T6.4).
    pub fn has_sequence_index(self) -> bool {
        matches!(self, Self::UnreliableSequenced | Self::ReliableSequenced)
    }

    /// Types 1, 3, 4 and 7 carry an ordering index and channel (spec T6.5, T6.6).
    pub fn has_ordering(self) -> bool {
        matches!(
            self,
            Self::UnreliableSequenced
                | Self::ReliableOrdered
                | Self::ReliableSequenced
                | Self::ReliableOrderedWithReceipt
        )
    }
}

/// Ordering index and channel of an ordered frame (spec T6.5, T6.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrderingInfo {
    /// Counts messages on the channel; the same in every piece of a split message.
    pub index: u32,
    /// The channel, 0 to 14 in use (spec E3.1).
    pub channel: u8,
}

/// Which piece of a split message a frame holds (spec T6.7 to T6.9).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SplitInfo {
    /// Number of pieces in the message.
    pub count: u32,
    /// Identifies the message; the same in every piece.
    pub id: u16,
    /// 0-based position of this piece.
    pub index: u32,
}

/// One frame: a message or one piece of a split message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    /// Delivery type.
    pub reliability: Reliability,
    /// Reliable index, present exactly for the types that carry one.
    pub reliable_index: Option<u32>,
    /// Sequence index, present exactly for the types that carry one.
    pub sequence_index: Option<u32>,
    /// Ordering index and channel, present exactly for the types that carry them.
    pub ordering: Option<OrderingInfo>,
    /// Split fields, present when the split flag is set.
    pub split: Option<SplitInfo>,
    /// The low four flag bits, zero in every frame seen (spec T6.1); kept for exact re-encoding.
    pub reserved_flag_bits: u8,
    /// The message bytes, or one piece of them.
    pub payload: Vec<u8>,
}

impl Frame {
    /// An unreliable, unsplit frame.
    pub fn unreliable(payload: Vec<u8>) -> Self {
        Self::plain(Reliability::Unreliable, payload)
    }

    /// A reliable, unsplit frame.
    pub fn reliable(reliable_index: u32, payload: Vec<u8>) -> Self {
        Self {
            reliable_index: Some(reliable_index),
            ..Self::plain(Reliability::Reliable, payload)
        }
    }

    /// A reliable ordered, unsplit frame.
    pub fn reliable_ordered(reliable_index: u32, ordering: OrderingInfo, payload: Vec<u8>) -> Self {
        Self {
            reliable_index: Some(reliable_index),
            ordering: Some(ordering),
            ..Self::plain(Reliability::ReliableOrdered, payload)
        }
    }

    /// The same frame marked as one piece of a split message.
    pub fn with_split(mut self, split: SplitInfo) -> Self {
        self.split = Some(split);
        self
    }

    fn plain(reliability: Reliability, payload: Vec<u8>) -> Self {
        Self {
            reliability,
            reliable_index: None,
            sequence_index: None,
            ordering: None,
            split: None,
            reserved_flag_bits: 0,
            payload,
        }
    }

    /// Reads one frame.
    pub fn read(r: &mut Reader) -> Result<Self> {
        let flags = r.u8()?;
        let reliability = Reliability::from_bits(flags >> RELIABILITY_SHIFT);
        let payload_bits = usize::from(r.u16()?);
        if !payload_bits.is_multiple_of(BITS_PER_BYTE) {
            return Err(ProtocolError::InvalidValue(
                "frame length is not a whole number of bytes",
            ));
        }
        let reliable_index = reliability
            .has_reliable_index()
            .then(|| r.u24_le())
            .transpose()?;
        let sequence_index = reliability
            .has_sequence_index()
            .then(|| r.u24_le())
            .transpose()?;
        let ordering = reliability
            .has_ordering()
            .then(|| read_ordering(r))
            .transpose()?;
        let split = (flags & SPLIT_FLAG != 0)
            .then(|| read_split(r))
            .transpose()?;
        let payload = r.take(payload_bits / BITS_PER_BYTE)?.to_vec();
        Ok(Self {
            reliability,
            reliable_index,
            sequence_index,
            ordering,
            split,
            reserved_flag_bits: flags & RESERVED_FLAG_BITS,
            payload,
        })
    }

    /// Writes one frame. Fails when an index is missing or present against the reliability type, or the payload is
    /// longer than the 16-bit bit length allows.
    pub fn write(&self, w: &mut Writer) {
        let split_bit = if self.split.is_some() { SPLIT_FLAG } else { 0 };
        w.u8((self.reliability as u8) << RELIABILITY_SHIFT
            | split_bit
            | (self.reserved_flag_bits & RESERVED_FLAG_BITS));
        match u16::try_from(self.payload.len() * BITS_PER_BYTE) {
            Ok(bits) => w.u16(bits),
            Err(_) => w.reject(ProtocolError::TooLong {
                what: "frame payload",
            }),
        }
        self.write_indices(w);
        if let Some(split) = self.split {
            w.u32(split.count);
            w.u16(split.id);
            w.u32(split.index);
        }
        w.bytes(&self.payload);
    }

    fn write_indices(&self, w: &mut Writer) {
        let wanted = (
            self.reliability.has_reliable_index(),
            self.reliability.has_sequence_index(),
            self.reliability.has_ordering(),
        );
        let present = (
            self.reliable_index.is_some(),
            self.sequence_index.is_some(),
            self.ordering.is_some(),
        );
        if wanted != present {
            w.reject(ProtocolError::InvalidValue(
                "frame indices do not match the reliability type",
            ));
            return;
        }
        if let Some(index) = self.reliable_index {
            w.u24_le(index);
        }
        if let Some(index) = self.sequence_index {
            w.u24_le(index);
        }
        if let Some(ordering) = self.ordering {
            w.u24_le(ordering.index);
            w.u8(ordering.channel);
        }
    }
}

fn read_ordering(r: &mut Reader) -> Result<OrderingInfo> {
    Ok(OrderingInfo {
        index: r.u24_le()?,
        channel: r.u8()?,
    })
}

fn read_split(r: &mut Reader) -> Result<SplitInfo> {
    Ok(SplitInfo {
        count: r.u32()?,
        id: r.u16()?,
        index: r.u32()?,
    })
}

/// Cuts a message into the pieces of a split message (spec T8.1): every piece is [`SPLIT_PIECE_BYTES`] long except
/// the last. An empty message gives no pieces.
pub fn split_pieces(message: &[u8]) -> impl Iterator<Item = &[u8]> {
    message.chunks(SPLIT_PIECE_BYTES)
}

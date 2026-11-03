//! A packet body decoded as far as the spec goes, with every byte kept (spec E1.3, packets-first-set "Ranges").

use crate::error::{ProtocolError, Result};
use crate::game::direction::Direction;
use crate::game::message::Message;
use crate::reader::Reader;
use crate::writer::Writer;

/// How much of a body was decoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DecodeStatus {
    /// Every byte belongs to a decoded field.
    Full,
    /// A prefix is decoded; the rest is the tail.
    Partial,
    /// The spec has no layout for this (direction, type id).
    NoCodec,
    /// A layout exists but this body does not fit it.
    Failed,
}

/// A packet body. Decoding never fails and never drops bytes: [`Packet::encode_body`] returns the input bytes.
#[derive(Debug, Clone, PartialEq)]
pub enum Packet {
    /// The head decoded; `tail` holds the bytes after it (empty when everything was decoded).
    Decoded {
        /// The decoded fields.
        message: Message,
        /// Bytes after the decoded fields.
        tail: Vec<u8>,
    },
    /// No layout is specified for this (direction, type id), including ids above 302.
    NoCodec {
        /// The body as received.
        body: Vec<u8>,
    },
    /// The layout did not fit the body (truncated, unsupported variant, bad value).
    Failed {
        /// Why decoding stopped.
        error: ProtocolError,
        /// The body as received.
        body: Vec<u8>,
    },
}

impl Packet {
    /// Decodes a body.
    pub fn decode(direction: Direction, type_id: u16, body: &[u8]) -> Self {
        let mut r = Reader::new(body);
        match Message::read(direction, type_id, &mut r) {
            Ok(Some(message)) => Self::Decoded {
                message,
                tail: r.rest().to_vec(),
            },
            Ok(None) => Self::NoCodec {
                body: body.to_vec(),
            },
            Err(error) => Self::Failed {
                error,
                body: body.to_vec(),
            },
        }
    }

    /// The body bytes. For a packet decoded from bytes this equals those bytes.
    pub fn encode_body(&self) -> Result<Vec<u8>> {
        match self {
            Self::Decoded { message, tail } => {
                let mut w = Writer::new();
                message.write(&mut w);
                w.bytes(tail);
                w.finish()
            }
            Self::NoCodec { body } | Self::Failed { body, .. } => Ok(body.clone()),
        }
    }

    /// How much of the body was decoded.
    pub fn status(&self) -> DecodeStatus {
        match self {
            Self::Decoded { tail, .. } if tail.is_empty() => DecodeStatus::Full,
            Self::Decoded { .. } => DecodeStatus::Partial,
            Self::NoCodec { .. } => DecodeStatus::NoCodec,
            Self::Failed { .. } => DecodeStatus::Failed,
        }
    }

    /// Length of the undecoded part: the tail, or the whole body when nothing was decoded.
    pub fn undecoded_bytes(&self, body_len: usize) -> usize {
        match self {
            Self::Decoded { tail, .. } => tail.len(),
            Self::NoCodec { .. } | Self::Failed { .. } => body_len,
        }
    }
}

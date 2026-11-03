//! Joining split pieces back into whole messages (spec T8.3).

use std::collections::BTreeMap;

use crate::error::{ProtocolError, Result};
use crate::raknet::frame::Frame;

/// Most pieces one message may have. The spec saw 12 (T8.3) and does not pin an upper limit; this bound keeps a bad
/// sender from making the receiver hold memory for a message that never completes. About 1.4 MB at 1,432 bytes a piece.
pub const MAX_SPLIT_PIECES: u32 = 1024;

/// Collects the pieces of split messages from one sender. Pieces may arrive in any order and in different
/// datagrams. Use one `Reassembler` per direction of a connection.
#[derive(Debug, Default)]
pub struct Reassembler {
    pending: BTreeMap<u16, PendingMessage>,
}

#[derive(Debug)]
struct PendingMessage {
    piece_count: u32,
    pieces: BTreeMap<u32, Vec<u8>>,
}

impl Reassembler {
    /// An empty reassembler.
    pub fn new() -> Self {
        Self::default()
    }

    /// Messages still waiting for pieces.
    pub fn pending_messages(&self) -> usize {
        self.pending.len()
    }

    /// Takes one frame. An unsplit frame returns its payload at once; a piece returns the whole message when it is
    /// the last one missing, and `None` otherwise. A piece with an impossible count or index is an error.
    pub fn push(&mut self, frame: &Frame) -> Result<Option<Vec<u8>>> {
        let Some(split) = frame.split else {
            return Ok(Some(frame.payload.clone()));
        };
        if split.count == 0 || split.count > MAX_SPLIT_PIECES {
            return Err(ProtocolError::InvalidValue("split piece count"));
        }
        if split.index >= split.count {
            return Err(ProtocolError::InvalidValue("split piece index"));
        }
        let message = self
            .pending
            .entry(split.id)
            .or_insert_with(|| PendingMessage {
                piece_count: split.count,
                pieces: BTreeMap::new(),
            });
        if message.piece_count != split.count {
            return Err(ProtocolError::InvalidValue(
                "split pieces disagree on the piece count",
            ));
        }
        message.pieces.insert(split.index, frame.payload.clone());
        if message.pieces.len() < message.piece_count as usize {
            return Ok(None);
        }
        let finished = self.pending.remove(&split.id);
        Ok(finished.map(|m| m.pieces.into_values().flatten().collect()))
    }
}

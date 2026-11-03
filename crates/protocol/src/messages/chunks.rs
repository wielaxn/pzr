//! Map chunk requests and downloads (spec P3).

use crate::error::Result;
use crate::reader::Reader;
use crate::writer::Writer;

/// Bytes of compressed chunk data in one piece (spec P3.2).
pub const CHUNK_PIECE_BYTES: usize = 1000;

/// One entry of a chunk request list (spec P3.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChunkRequest {
    /// Request number, counting up from 0 across lists.
    pub number: i32,
    /// Chunk x (tile x divided by 8).
    pub chunk_x: i32,
    /// Chunk y.
    pub chunk_y: i32,
    /// Checksum of the copy the client already has, or 0.
    pub known_crc: i64,
}

/// Client to server (id 41): chunks the client wants.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChunkRequestList {
    /// The requests.
    pub requests: Vec<ChunkRequest>,
}

impl ChunkRequestList {
    /// Reads the list.
    pub fn read(r: &mut Reader) -> Result<Self> {
        let count = r.count_i32()?;
        let requests = r.list(count, |r| {
            Ok(ChunkRequest {
                number: r.i32()?,
                chunk_x: r.i32()?,
                chunk_y: r.i32()?,
                known_crc: r.i64()?,
            })
        })?;
        Ok(Self { requests })
    }

    /// Writes the list.
    pub fn write(&self, w: &mut Writer) {
        w.count_i32(self.requests.len(), "chunk requests");
        for request in &self.requests {
            w.i32(request.number);
            w.i32(request.chunk_x);
            w.i32(request.chunk_y);
            w.i64(request.known_crc);
        }
    }
}

/// Server to client (id 40): one piece of one compressed chunk (spec P3.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChunkPiece {
    /// The request number being answered.
    pub request: i32,
    /// How many pieces the chunk has.
    pub piece_count: i32,
    /// This piece's 0-based position.
    pub piece_index: i32,
    /// Length of the whole compressed chunk.
    pub total_length: i32,
    /// Where this piece starts in the compressed stream.
    pub offset: i32,
    /// The piece's bytes.
    pub data: Vec<u8>,
}

impl ChunkPiece {
    /// Reads the piece.
    pub fn read(r: &mut Reader) -> Result<Self> {
        let request = r.i32()?;
        let piece_count = r.i32()?;
        let piece_index = r.i32()?;
        let total_length = r.i32()?;
        let offset = r.i32()?;
        let length = r.count_i32()?;
        Ok(Self {
            request,
            piece_count,
            piece_index,
            total_length,
            offset,
            data: r.take(length)?.to_vec(),
        })
    }

    /// Writes the piece.
    pub fn write(&self, w: &mut Writer) {
        w.i32(self.request);
        w.i32(self.piece_count);
        w.i32(self.piece_index);
        w.i32(self.total_length);
        w.i32(self.offset);
        w.count_i32(self.data.len(), "chunk piece");
        w.bytes(&self.data);
    }
}

/// Client to server (id 216): ask for the object state of chunks (spec P3.7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChunkObjectStateRequest {
    /// The count field as sent: twice the number of chunks. `count / 2` pairs follow (none when negative); other bytes stay in the tail.
    pub count: i32,
    /// (chunk x, chunk y) pairs.
    pub chunks: Vec<(i16, i16)>,
}

impl ChunkObjectStateRequest {
    /// Reads the request.
    pub fn read(r: &mut Reader) -> Result<Self> {
        let count = r.i32()?;
        let pair_count = usize::try_from(count / 2).unwrap_or(0);
        let chunks = r.list(pair_count, |r| Ok((r.i16()?, r.i16()?)))?;
        Ok(Self { count, chunks })
    }

    /// Writes the request.
    pub fn write(&self, w: &mut Writer) {
        w.i32(self.count);
        for &(x, y) in &self.chunks {
            w.i16(x);
            w.i16(y);
        }
    }
}

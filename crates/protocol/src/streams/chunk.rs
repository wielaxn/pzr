//! Map chunk downloads: pieces joined into a zlib stream, inflated, and the inflated header checked (spec P3.2 to
//! P3.6).

use std::collections::BTreeMap;

use flate2::{Decompress, FlushDecompress, Status};

use crate::error::{ProtocolError, Result};
use crate::messages::chunks::{CHUNK_PIECE_BYTES, ChunkPiece};
use crate::reader::Reader;

/// Bytes of the header at the start of an inflated chunk (spec P3.3 to P3.6).
pub const CHUNK_HEADER_BYTES: usize = 17;
/// World-save version byte of the pinned build, 251 in all 596 chunks of the capture (spec P3.4).
pub const CHUNK_SAVE_VERSION: u8 = 251;

const SAVE_VERSION_OFFSET: usize = 4;
/// The inflated length (i32) starts here and is followed by the checksum (i64).
const LENGTH_FIELD_OFFSET: usize = 5;
/// Smallest step the output buffer grows by while inflating.
const MIN_OUTPUT_GROWTH: usize = 16 * 1024;

/// The pieces of one chunk download, collected by piece index.
#[derive(Debug, Clone, Default)]
pub struct ChunkDownload {
    pieces: BTreeMap<i32, ChunkPiece>,
}

/// The inflated bytes of a chunk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InflatedChunk {
    /// The chunk file bytes, header included.
    pub bytes: Vec<u8>,
}

impl ChunkDownload {
    /// An empty download.
    pub fn new() -> Self {
        Self::default()
    }

    /// Takes one piece; a piece with the same index replaces the earlier one.
    pub fn add(&mut self, piece: ChunkPiece) {
        self.pieces.insert(piece.piece_index, piece);
    }

    /// The compressed stream, when the pieces are all there and agree with each other: indices 0 to count-1, count =
    /// ceil(total / 1000), each piece at offset index x 1000, lengths adding up to the total (spec P3.2).
    pub fn compressed_stream(&self) -> Result<Vec<u8>> {
        let first = self
            .pieces
            .values()
            .next()
            .ok_or(ProtocolError::InvalidValue("no chunk pieces"))?;
        let expected_pieces = pieces_needed(first.total_length)?;
        let in_order = self
            .pieces
            .keys()
            .copied()
            .eq(0..i32::try_from(expected_pieces).unwrap_or(i32::MAX));
        let counted = i64::from(first.piece_count) == expected_pieces as i64;
        let placed = self.pieces.values().all(|piece| {
            i64::from(piece.offset) == i64::from(piece.piece_index) * CHUNK_PIECE_BYTES as i64
        });
        let stream: Vec<u8> = self
            .pieces
            .values()
            .flat_map(|p| p.data.iter().copied())
            .collect();
        let sized = i64::try_from(stream.len()).ok() == Some(i64::from(first.total_length));
        if in_order && counted && placed && sized {
            Ok(stream)
        } else {
            Err(ProtocolError::InvalidValue(
                "chunk pieces do not fit together",
            ))
        }
    }
}

fn pieces_needed(total_length: i32) -> Result<usize> {
    let total = usize::try_from(total_length)
        .map_err(|_| ProtocolError::InvalidValue("negative chunk length"))?;
    Ok(total.div_ceil(CHUNK_PIECE_BYTES))
}

/// Inflates a complete zlib stream (RFC 1950). The stream must end exactly at the end of the input and inflate to at
/// most `max_output` bytes; `max_output` is the caller's safety bound, not a protocol value.
pub fn inflate_zlib(input: &[u8], max_output: usize) -> Result<InflatedChunk> {
    let mut decoder = Decompress::new(true);
    let mut out = Vec::new();
    loop {
        make_room(&mut out, max_output)?;
        let consumed_before = decoder.total_in();
        let written_before = out.len();
        let consumed = usize::try_from(consumed_before).unwrap_or(input.len());
        let status = decoder
            .decompress_vec(&input[consumed..], &mut out, FlushDecompress::Finish)
            .map_err(|_| ProtocolError::BadCompressedStream("corrupt data"))?;
        if status == Status::StreamEnd {
            break;
        }
        if decoder.total_in() == consumed_before && out.len() == written_before {
            return Err(ProtocolError::BadCompressedStream("stream ends early"));
        }
    }
    let consumed = usize::try_from(decoder.total_in()).unwrap_or(input.len());
    if consumed != input.len() {
        return Err(ProtocolError::TrailingBytes {
            count: input.len() - consumed,
        });
    }
    Ok(InflatedChunk { bytes: out })
}

/// Makes sure the output has free space, growing it by its own size up to the limit.
fn make_room(out: &mut Vec<u8>, max_output: usize) -> Result<()> {
    if out.len() < out.capacity() {
        return Ok(());
    }
    if out.len() >= max_output {
        return Err(ProtocolError::BadCompressedStream(
            "inflates past the limit",
        ));
    }
    let growth = out
        .capacity()
        .max(MIN_OUTPUT_GROWTH)
        .min(max_output - out.len());
    out.reserve_exact(growth);
    Ok(())
}

/// Checks the 17-byte header of an inflated chunk: save version 251, the inflated length, and the CRC-32 of the
/// bytes after the header in the low 32 bits of a 64-bit field (spec P3.4 to P3.6).
pub fn verify_chunk_header(inflated: &[u8]) -> bool {
    if inflated.len() < CHUNK_HEADER_BYTES || inflated[SAVE_VERSION_OFFSET] != CHUNK_SAVE_VERSION {
        return false;
    }
    let mut r = Reader::new(&inflated[LENGTH_FIELD_OFFSET..CHUNK_HEADER_BYTES]);
    let (Ok(length), Ok(checksum)) = (r.i32(), r.i64()) else {
        return false;
    };
    let body_checksum = crc32fast::hash(&inflated[CHUNK_HEADER_BYTES..]);
    usize::try_from(length) == Ok(inflated.len()) && checksum == i64::from(body_checksum)
}

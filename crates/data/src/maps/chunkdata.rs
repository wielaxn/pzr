//! The collision summary `chunkdata_X_Y.bin` of a cell (spec map-files.md K1 to K3, format only). The file is
//! handed to the collision and population subsystem (phase 5); this reads its layout.

use super::MapFileError;
use super::bytes::ByteReader;
use super::grid::{CELL_CHUNKS, CHUNKS_PER_CELL, SQUARES_PER_CHUNK_LEVEL};

/// K1: the one kind followed by a byte per square.
const MIXED_KIND: u8 = 2;
/// K1: the largest kind seen without square bytes.
const LARGEST_KIND: u8 = 5;

/// K1, K2: one chunk's record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChunkCollision {
    /// Kinds 0, 1, 3, 4, 5: one value for the whole chunk.
    Uniform(u8),
    /// Kind 2: a byte per square, index x + 8 y.
    Mixed(Vec<u8>),
}

/// A cell's collision summary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollisionSummary {
    pub version: u16,
    /// K1: chunk-y major (index 32 ly + lx).
    pub chunks: Vec<ChunkCollision>,
    pub trailing_bytes: usize,
}

impl CollisionSummary {
    /// The record of chunk (lx, ly) of the cell.
    pub fn chunk(&self, lx: i32, ly: i32) -> Option<&ChunkCollision> {
        self.chunks.get((ly * CELL_CHUNKS + lx) as usize)
    }
}

/// K1: reads a collision summary. Never panics.
pub fn read_collision_summary(bytes: &[u8]) -> Result<CollisionSummary, MapFileError> {
    let mut reader = ByteReader::new(bytes);
    let short = || MapFileError::new("collision summary ends early");
    let version_bytes = reader.take(2).ok_or_else(short)?;
    let version = u16::from_be_bytes([version_bytes[0], version_bytes[1]]);
    let mut chunks = Vec::with_capacity(CHUNKS_PER_CELL);
    for _ in 0..CHUNKS_PER_CELL {
        let kind = reader.take(1).ok_or_else(short)?[0];
        let record = match kind {
            MIXED_KIND => {
                let squares = reader.take(SQUARES_PER_CHUNK_LEVEL).ok_or_else(short)?;
                ChunkCollision::Mixed(squares.to_vec())
            }
            k if k <= LARGEST_KIND => ChunkCollision::Uniform(k),
            k => return Err(MapFileError::new(format!("unknown chunk kind {k}"))),
        };
        chunks.push(record);
    }
    Ok(CollisionSummary {
        version,
        chunks,
        trailing_bytes: reader.remaining(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixed_chunks_carry_a_byte_per_square_and_others_none() {
        let mut bytes = vec![0, 1, MIXED_KIND];
        bytes.extend((0..64).map(|i| i as u8));
        bytes.push(4);
        bytes.extend(std::iter::repeat_n(0, CHUNKS_PER_CELL - 2));
        let summary = read_collision_summary(&bytes).unwrap();
        assert_eq!(summary.version, 1);
        assert_eq!(summary.trailing_bytes, 0);
        match summary.chunk(0, 0) {
            Some(ChunkCollision::Mixed(squares)) => assert_eq!(squares[9], 9),
            other => panic!("chunk 0,0 is mixed, got {other:?}"),
        }
        assert_eq!(summary.chunk(1, 0), Some(&ChunkCollision::Uniform(4)));
        assert!(read_collision_summary(&bytes[..100]).is_err());
        let mut bad = bytes.clone();
        bad[2] = 9;
        assert!(read_collision_summary(&bad).is_err());
    }
}

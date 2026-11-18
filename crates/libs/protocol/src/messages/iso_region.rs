//! The iso region data packet (id 193, server to client; spec sync-world-objects).

use crate::error::{ProtocolError, Result};
use crate::reader::Reader;
use crate::writer::Writer;

/// Bytes of a chunk block before its flag bytes: version, chunk x, chunk y, data length, highest level, flag byte count.
const CHUNK_HEAD_BYTES: usize = 24;
/// Bytes of the block length field in front of every block; the length counts them too.
const BLOCK_LENGTH_BYTES: usize = 4;

/// One chunk block of the iso region data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IsoRegionChunk {
	/// Data version.
	pub version: i32,
	/// Chunk x.
	pub chunk_x: i32,
	/// Chunk y.
	pub chunk_y: i32,
	/// Length of the region data.
	pub data_length: i32,
	/// Highest level.
	pub highest_z: i32,
	/// The flag bytes of the chunk.
	pub flags: Vec<u8>,
}

/// The region data the server sends a joining client: the server time, then chunk blocks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IsoRegionData {
	/// Server time.
	pub server_time: i64,
	/// Total bytes as sent.
	pub total_bytes: i32,
	/// The chunk blocks.
	pub chunks: Vec<IsoRegionChunk>,
}

impl IsoRegionChunk {
	fn read(r: &mut Reader) -> Result<Self> {
		let block_length = r.count_i32()?;
		let start = r.remaining();
		let version = r.i32()?;
		let chunk_x = r.i32()?;
		let chunk_y = r.i32()?;
		let data_length = r.i32()?;
		let highest_z = r.i32()?;
		let flag_count = r.count_i32()?;
		let flags = r.take(flag_count)?.to_vec();
		if start - r.remaining() + BLOCK_LENGTH_BYTES != block_length {
			return Err(ProtocolError::InvalidValue("iso region block length"));
		}
		Ok(Self {
			version,
			chunk_x,
			chunk_y,
			data_length,
			highest_z,
			flags,
		})
	}

	fn write(&self, w: &mut Writer) {
		w.count_i32(BLOCK_LENGTH_BYTES + CHUNK_HEAD_BYTES + self.flags.len(), "iso region block");
		w.i32(self.version);
		w.i32(self.chunk_x);
		w.i32(self.chunk_y);
		w.i32(self.data_length);
		w.i32(self.highest_z);
		w.count_i32(self.flags.len(), "iso region flags");
		w.bytes(&self.flags);
	}
}

impl IsoRegionData {
	/// Reads the packet.
	pub fn read(r: &mut Reader) -> Result<Self> {
		let server_time = r.i64()?;
		let total_bytes = r.i32()?;
		let count = r.count_i32()?;
		let chunks = r.list(count, IsoRegionChunk::read)?;
		Ok(Self {
			server_time,
			total_bytes,
			chunks,
		})
	}

	/// Writes the packet.
	pub fn write(&self, w: &mut Writer) {
		w.i64(self.server_time);
		w.i32(self.total_bytes);
		w.count_i32(self.chunks.len(), "iso region chunks");
		for chunk in &self.chunks {
			chunk.write(w);
		}
	}
}

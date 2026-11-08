//! Data that spans many packets: download parts reassembled into a data set, the connection details inside data set
//! 0, and map chunk pieces joined and inflated.

pub mod chunk;
pub mod connection_details;
pub mod download;

pub use chunk::{ChunkDownload, InflatedChunk, inflate_zlib, verify_chunk_header};
pub use connection_details::ConnectionDetails;
pub use download::{AssembledDownload, DownloadParts};

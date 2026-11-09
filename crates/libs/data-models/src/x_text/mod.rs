//! Reader for DirectX text files (`xof 0303txt 0032`): model files (frames, meshes, skin weights, materials) and clip files (frames,
//! tick rate, one animation set) of the install (spec models-formats MF3, MF4; animation-clips AC1 to AC5).
//!
//! The reader is one pass over the bytes with no intermediate token list: numbers are parsed where they stand, blocks the caller does not
//! want are skipped by brace matching, and a clip keeps all its keys in three lists.

mod animation_reader;
mod block_header;
mod mesh_reader;
mod parser;
mod parts;
mod scanner;

pub use parts::XParts;

use crate::ModelError;
use crate::types::XFile;

/// Reads the parts of a DirectX text file that `parts` asks for.
pub fn read_x(bytes: &[u8], parts: XParts) -> Result<XFile, ModelError> {
	parser::parse(bytes, parts)
}

/// Reads a model file: the skeleton, the meshes and the materials.
pub fn read_model_file(bytes: &[u8]) -> Result<XFile, ModelError> {
	read_x(bytes, XParts::MODEL)
}

/// Reads a clip file: the skeleton, the tick rate and the animation set.
pub fn read_clip_file(bytes: &[u8]) -> Result<XFile, ModelError> {
	read_x(bytes, XParts::CLIP)
}

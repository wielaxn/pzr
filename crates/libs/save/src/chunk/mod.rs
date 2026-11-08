//! Map chunk files: `map/<cx>/<cy>.bin`, the squares and objects a world has loaded
//! (spec save.chunks.container.001, save.chunks.squares.001, save.chunks.erosion.001).

mod erosion;
mod file;
mod square;

pub use erosion::{
	ChunkErosion, ErosionKind, ErosionRegion, NaturalGround, SquareErosion, WallCrackTop,
	WallVineTop,
};
pub use file::{
	AttachmentState, Blending, CHUNK_SIDE, COLUMNS_PER_CHUNK, ChunkFile, FloorBloodSplat,
	GeneratorPosition, LevelSquare, SAVE_VERSION, SquareColumn,
};
pub use square::{Square, SquareExtras};

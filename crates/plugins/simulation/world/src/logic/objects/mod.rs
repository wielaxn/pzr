//! Objects made from the tile names of a newly created chunk (spec map-files.md O1 to O17, W3, P6).
//!
//! [`TileSprites`] holds the sprite definitions as the world changes them (O5); [`create_chunk`] makes a chunk's
//! squares and objects from the meta grid's folders.

mod chunk;
mod kinds;
mod sprites;
mod square;

#[cfg(test)]
mod tests;

pub use chunk::{ChunkTiles, CreatedChunk, SquareInChunk, chunk_tiles, create_chunk};
pub use kinds::{ObjectKind, TileRole, tile_role};
pub use sprites::{SpriteKey, TileSprites, WindowVariant};
pub use square::{MapObject, SquareObjects};

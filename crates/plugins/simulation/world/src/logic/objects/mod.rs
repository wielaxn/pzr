//! Objects made from the tile names of a newly created chunk (spec map-files.md O1 to O17, W3, P6).
//!
//! [`TileSprites`] holds the sprite definitions as the world changes them (O5); [`create_chunk`] makes a chunk's
//! squares and objects from the meta grid's folders.

mod chunk;
mod containers;
mod kinds;
mod sprites;
mod square;
mod trees;

#[cfg(test)]
mod tests;

pub use chunk::{ChunkTiles, CreatedChunk, SquareInChunk, chunk_tiles, create_chunk};
pub use containers::{
	ContainerSpec, DEFAULT_CONTAINER_CAPACITY, DEFAULT_FREEZER_CAPACITY, FREEZER_TYPE,
	container_clicked_on, containers_of_sprite,
};
pub use kinds::{ObjectKind, TileRole, tile_role};
pub use sprites::{SpriteKey, TileSprites, WindowVariant};
pub use square::{MapObject, SquareObjects};
pub use trees::{DEFAULT_TREE_SIZE, LARGEST_TREE_SIZE, log_yield, tree_health, tree_size};

//! Tile definitions (spec `spec/data/tile-definitions.md`): the binary tile files of the install and of mods turned
//! into the sprite name table, with each sprite's id, object type, properties, flags and sprite grid, and the
//! companion files the renderer reads ([`companion`]: seating, seams, geometry, sprite models, depth).
//!
//! [`stock_tile_files`] and [`mod_tile_files`] find the files, [`read_entity_sprites`] the sprites entity scripts
//! name, and [`load_sprite_table`] builds the table: the value registry, every tile's pairs, the rules over each
//! tileset, then the start-up changes. [`view`] gives the values Lua reads (G1 to G6).

pub mod companion;
mod entities;
mod file;
mod load;
mod names;
mod registry;
mod rules;
mod shared;
mod sprite;
pub mod view;

#[cfg(test)]
mod tests;

pub use entities::{entities_of_module, read_entity_sprites};
pub use file::{TileFile, TilesetRecord, read_tile_file};
pub use load::{
	EntitySprites, STOCK_TILE_FILES, STOCK_TILE_FOLDER, SpriteTable, TileFileInput,
	load_sprite_table, mod_tile_files, stock_tile_files,
};
pub use names::{FLAG_TYPES, OBJECT_TYPES, flag_index, object_type_index};
pub use registry::ValueRegistry;
pub use shared::Shared;
pub use sprite::{Flags, GridPlace, Properties, Sprite};

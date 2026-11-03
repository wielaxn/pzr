//! Loading the world from an install: map folders, tile definitions, and the squares of chunks created on demand.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use pz_data::maps::grid::{CHUNK_SQUARES, ChunkPos, chunk_of};
use pz_data::maps::objects::{CreatedChunk, TileSprites, create_chunk};
use pz_data::maps::{DEFAULT_MAP_SETTING, MetaGrid, maps_root, open_map_folders};
use pz_data::script::script_sources;
use pz_data::tiles::{load_sprite_table, read_entity_sprites, stock_tile_files};

/// One object of a square: the sprite it shows and the sprites attached to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectSprites {
    pub shown: String,
    pub attached: Vec<String>,
}

/// What one square holds: its objects in list order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SquareContents {
    pub objects: Vec<ObjectSprites>,
}

impl SquareContents {
    /// The sprites in drawing order: each object's shown sprite, then the sprites attached to it.
    pub fn sprite_names(&self) -> Vec<String> {
        self.objects
            .iter()
            .flat_map(|o| std::iter::once(o.shown.clone()).chain(o.attached.iter().cloned()))
            .collect()
    }
}

/// The loaded map and sprite definitions of an install, with the chunks made so far.
pub struct WorldSource {
    grid: MetaGrid,
    sprites: TileSprites,
    chunks: HashMap<ChunkPos, CreatedChunk>,
    /// Problems met while loading and creating chunks (the game logs and carries on).
    pub problems: Vec<String>,
}

impl WorldSource {
    /// Reads the map folders of the default `Map` setting and the stock tile definitions of an install.
    pub fn open(install: &Path) -> Result<WorldSource, String> {
        let roots: Vec<PathBuf> = vec![maps_root(install)];
        let found = open_map_folders(DEFAULT_MAP_SETTING, &roots).map_err(|e| e.to_string())?;
        let grid = MetaGrid::load(found.folders);
        let entities =
            read_entity_sprites(&script_sources(install, &[])).map_err(|e| e.to_string())?;
        let table = load_sprite_table(&stock_tile_files(install), &[], &entities);
        let mut problems = grid.problems.clone();
        problems.extend(table.problems.iter().cloned());
        Ok(WorldSource {
            grid,
            sprites: TileSprites::new(table.sprites),
            chunks: HashMap::new(),
            problems,
        })
    }

    /// The loaded map's rooms and buildings.
    pub fn grid(&self) -> &MetaGrid {
        &self.grid
    }

    /// Makes the chunk holding a square if it is not made yet.
    pub fn ensure_chunk_of(&mut self, x: i32, y: i32) {
        let pos = (chunk_of(x), chunk_of(y));
        if self.chunks.contains_key(&pos) {
            return;
        }
        let created = create_chunk(&self.grid, &mut self.sprites, pos);
        self.problems.extend(created.problems.iter().cloned());
        self.chunks.insert(pos, created);
    }

    /// The square at (x, y, z), `None` when its chunk is not made or the square does not exist.
    pub fn square_at(&self, x: i32, y: i32, z: i32) -> Option<SquareContents> {
        let chunk = self.chunks.get(&(chunk_of(x), chunk_of(y)))?;
        let (lx, ly) = local_square(x, y);
        let objects = chunk.squares.get(&(z, lx, ly))?;
        let objects = objects
            .objects
            .iter()
            .map(|object| ObjectSprites {
                shown: self.sprites.name(object.visible_sprite()).to_owned(),
                attached: object
                    .attached
                    .iter()
                    .map(|&key| self.sprites.name(key).to_owned())
                    .collect(),
            })
            .collect();
        Some(SquareContents { objects })
    }
}

/// A square's place inside its chunk.
fn local_square(x: i32, y: i32) -> (u8, u8) {
    let side = CHUNK_SQUARES;
    (x.rem_euclid(side) as u8, y.rem_euclid(side) as u8)
}

//! Creating a chunk from the map files: which folder gives each square's tiles (W3), the squares that exist, and
//! the objects their tiles make (spec map-files.md "From tiles to objects").

use std::collections::{BTreeMap, BTreeSet};

use super::sprites::TileSprites;
use super::square::SquareObjects;
use crate::maps::grid::{
    CHUNK_SQUARES, ChunkPos, SQUARES_PER_CHUNK_LEVEL, cell_of_chunk, chunk_in_cell,
};
use crate::maps::meta::MetaGrid;
use crate::maps::squares::listed_levels;

/// A square inside a chunk: level, x, y (the order squares are made in).
pub type SquareInChunk = (i32, u8, u8);

/// The tile names of a chunk's squares after the folder priority rule, by square.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChunkTiles {
    pub squares: BTreeMap<SquareInChunk, Vec<String>>,
    pub problems: Vec<String>,
}

/// W3: the highest-priority folder whose squares file holds the cell places its tiles first; every column it
/// gave a tile is done at every level; lower folders fill the other columns, until all 64 are done. A chunk that
/// cannot be read places nothing (P7).
pub fn chunk_tiles(grid: &MetaGrid, chunk: ChunkPos) -> ChunkTiles {
    let cell = (cell_of_chunk(chunk.0), cell_of_chunk(chunk.1));
    let local = chunk_in_cell(chunk);
    let mut tiles = ChunkTiles::default();
    let mut done: BTreeSet<(u8, u8)> = BTreeSet::new();
    for (priority, folder) in grid.folders.iter().enumerate() {
        let Some(header) = grid.header(priority, cell) else {
            continue;
        };
        let levels = listed_levels(header.lowest_level, header.highest_level);
        let squares = match folder.read_chunk(cell, local, levels) {
            Ok(Some(squares)) => squares,
            Ok(None) => continue,
            Err(e) => {
                tiles.problems.push(format!("{}: {e}", folder.name));
                continue;
            }
        };
        if folder.is_old_format() && !squares.squares.is_empty() {
            tiles.problems.push(format!(
                "{}: old-format map tiles placed without renaming (P8 is not specified)",
                folder.name
            ));
        }
        let mut used = BTreeSet::new();
        for square in &squares.squares {
            if done.contains(&(square.x, square.y)) {
                continue;
            }
            used.insert((square.x, square.y));
            let names = squares
                .tiles_of(square)
                .iter()
                .filter_map(|&n| usize::try_from(n).ok().and_then(|n| header.tiles.get(n)))
                .cloned()
                .collect();
            tiles.squares.insert((square.z, square.x, square.y), names);
        }
        done.extend(used);
        if done.len() == SQUARES_PER_CHUNK_LEVEL {
            break;
        }
    }
    tiles
}

/// A created chunk: every square that exists, with its objects (empty for the neighbours of squares with tiles).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CreatedChunk {
    pub squares: BTreeMap<SquareInChunk, SquareObjects>,
    pub problems: Vec<String>,
}

/// Creates a chunk from the map files: each square with tiles, in level, x, y order, places its tiles in file
/// order (O1 to O13, a missing tile name placing nothing, P6), then O14; the squares next to it in the chunk on the
/// same level exist too. `sprites` carries the window changes (O5) from chunk to chunk.
pub fn create_chunk(grid: &MetaGrid, sprites: &mut TileSprites, chunk: ChunkPos) -> CreatedChunk {
    let tiles = chunk_tiles(grid, chunk);
    let mut created = CreatedChunk {
        problems: tiles.problems,
        ..CreatedChunk::default()
    };
    for (&place, names) in &tiles.squares {
        let mut square = SquareObjects::default();
        for name in names {
            match sprites.key(name) {
                Some(tile) => square.place_tile(sprites, tile),
                None => created
                    .problems
                    .push(format!("Missing tile definition {name}")),
            }
        }
        square.apply_stack_replacements(sprites);
        created.squares.insert(place, square);
        for neighbour in neighbours_in_chunk(place) {
            created.squares.entry(neighbour).or_default();
        }
    }
    created
}

/// The squares around a square (itself included) inside the same chunk and level.
fn neighbours_in_chunk((z, x, y): SquareInChunk) -> impl Iterator<Item = SquareInChunk> {
    let side = 0..CHUNK_SQUARES;
    let (x, y) = (i32::from(x), i32::from(y));
    (-1..=1)
        .flat_map(move |dx| (-1..=1).map(move |dy| (x + dx, y + dy)))
        .filter(move |(nx, ny)| side.contains(nx) && side.contains(ny))
        .map(move |(nx, ny)| (z, nx as u8, ny as u8))
}

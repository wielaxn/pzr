//! Probe `map-survey`: reads every cell of the folders a `Map` setting loads, single-threaded, and prints the time
//! of each step and the counts of spec map-files.md H5 and P5 (a load-time measurement, not a harness).
//!
//! ```text
//! probe map-survey [--install DIR] [--map SETTING]
//! ```

use std::time::Instant;

use pz_data::maps::grid::{CELL_CHUNKS, collision_file_name, squares_file_name};
use pz_data::maps::squares::listed_levels;
use pz_data::maps::{
    ChunkCollision, DEFAULT_MAP_SETTING, MetaGrid, maps_root, open_map_folders, read_chunk_squares,
    read_chunk_table, read_collision_summary,
};

use crate::options;

/// Totals over every chunk of every cell.
#[derive(Default)]
struct SquareTotals {
    files: usize,
    bytes: usize,
    chunks: usize,
    squares: usize,
    tile_references: usize,
    most_tiles_on_a_square: usize,
    unreadable_chunks: usize,
}

pub fn run(args: &[String]) -> Result<(), String> {
    let options = options::parse(args, ".local/engine/map_survey.txt", &["--map"])?;
    let setting = options
        .extra
        .get("--map")
        .map_or(DEFAULT_MAP_SETTING, String::as_str);
    let started = Instant::now();
    let found =
        open_map_folders(setting, &[maps_root(&options.install)]).map_err(|e| e.to_string())?;
    let listed = started.elapsed();
    let grid = MetaGrid::load(found.folders);
    let headers = started.elapsed() - listed;
    println!(
        "headers: {} cells, {} rooms, {} listed buildings, {} problems in {:.3} s (folder listing {:.3} s)",
        grid.cells.len(),
        grid.rooms.len(),
        grid.building_list.len(),
        grid.problems.len(),
        headers.as_secs_f64(),
        listed.as_secs_f64()
    );
    let squares_started = Instant::now();
    let totals = read_every_chunk(&grid)?;
    let squares = squares_started.elapsed();
    println!(
        "squares: {} files, {} MB, {} chunks, {} squares with tiles, {} tile references, at most {} on a square, \
         {} unreadable chunks in {:.3} s",
        totals.files,
        totals.bytes / 1_000_000,
        totals.chunks,
        totals.squares,
        totals.tile_references,
        totals.most_tiles_on_a_square,
        totals.unreadable_chunks,
        squares.as_secs_f64()
    );
    let collision_started = Instant::now();
    let kinds = count_collision_kinds(&grid)?;
    println!(
        "collision summaries: chunk kinds {kinds:?} (files, unreadable, trailing bytes last) in {:.3} s",
        collision_started.elapsed().as_secs_f64()
    );
    println!("total: {:.3} s", started.elapsed().as_secs_f64());
    Ok(())
}

/// P1 to P5 over every chunk: each squares file read whole once, its chunks parsed from memory.
fn read_every_chunk(grid: &MetaGrid) -> Result<SquareTotals, String> {
    let mut totals = SquareTotals::default();
    for (priority, folder) in grid.folders.iter().enumerate() {
        for &cell in &folder.cells {
            let Some(bytes) = folder
                .read_whole(&squares_file_name(cell))
                .map_err(|e| e.to_string())?
            else {
                continue;
            };
            let Some(header) = grid.header(priority, cell) else {
                continue;
            };
            totals.files += 1;
            totals.bytes += bytes.len();
            let Ok(table) = read_chunk_table(&bytes) else {
                totals.unreadable_chunks += CELL_CHUNKS as usize * CELL_CHUNKS as usize;
                continue;
            };
            let levels = listed_levels(header.lowest_level, header.highest_level);
            for lx in 0..CELL_CHUNKS {
                for ly in 0..CELL_CHUNKS {
                    totals.chunks += 1;
                    let chunk = table
                        .chunk_start(lx, ly)
                        .and_then(|start| bytes.get(start..))
                        .and_then(|data| read_chunk_squares(data, levels.clone()).ok());
                    let Some(chunk) = chunk else {
                        totals.unreadable_chunks += 1;
                        continue;
                    };
                    totals.squares += chunk.squares.len();
                    totals.tile_references += chunk.tiles.len();
                    let most = chunk
                        .squares
                        .iter()
                        .map(|s| chunk.tiles_of(s).len())
                        .max()
                        .unwrap_or(0);
                    totals.most_tiles_on_a_square = totals.most_tiles_on_a_square.max(most);
                }
            }
        }
    }
    Ok(totals)
}

/// K1: chunks of each kind 0 to 5 over every collision summary, then files read, unreadable files and trailing
/// bytes.
fn count_collision_kinds(grid: &MetaGrid) -> Result<[usize; 9], String> {
    let mut counts = [0usize; 9];
    for folder in &grid.folders {
        for &cell in &folder.cells {
            let file = folder
                .read_whole(&collision_file_name(cell))
                .map_err(|e| e.to_string())?;
            let Some(bytes) = file else {
                continue;
            };
            counts[6] += 1;
            let Ok(summary) = read_collision_summary(&bytes) else {
                counts[7] += 1;
                continue;
            };
            counts[8] += summary.trailing_bytes;
            for chunk in &summary.chunks {
                let kind = match chunk {
                    ChunkCollision::Uniform(k) => usize::from(*k),
                    ChunkCollision::Mixed(_) => 2,
                };
                counts[kind] += 1;
            }
        }
    }
    Ok(counts)
}

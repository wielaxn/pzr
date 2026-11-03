//! Probe `maps`: the engine's meta grid and newly created chunks for harness `map_files` (format:
//! `tools/parity/map_files/README.md`; rules: spec `spec/data/map-files.md`).
//!
//! ```text
//! probe maps [--install DIR] [--out FILE] [--mod ID=MOD_FOLDER ...] [--map SETTING]
//!            [--chunks "WX,WY WX,WY ..." [--why LABEL]] [--room-at "X,Y,Z ..."]
//! ```
//!
//! Without `--chunks` the chunks are the harness sample (rules S1 and S2 of the spec's Harness section).

use std::collections::BTreeMap;
use std::path::PathBuf;

use pz_data::maps::grid::{CELL_CHUNKS, ChunkPos, chunk_of};
use pz_data::maps::objects::{TileSprites, create_chunk};
use pz_data::maps::{DEFAULT_MAP_SETTING, MetaGrid, maps_root, open_map_folders};
use pz_data::script::script_sources;
use pz_data::tiles::{load_sprite_table, mod_tile_files, read_entity_sprites, stock_tile_files};

use crate::dump::write_lines;
use crate::map_lines::{building_lines, cell_line, chunk_lines, meta_line, room_at_line};
use crate::options;
use pz_probe_kit::options::ProbeOptions;

/// Where the dump goes unless `--out` is given (harness `scenario.toml`, `[engine] output`).
const DEFAULT_OUTPUT: &str = ".local/engine/map_dump.jsonl";
/// The folders of a mod that can hold `media/maps` (item-scripts Files and order 5).
const MOD_CONTENT_FOLDERS: [&str; 2] = ["42", "common"];
/// Harness sample rule S1: cells with cx + cy even, one chunk at ((7 cx + 13 cy) mod 32, (11 cx + 3 cy) mod 32).
const S1_FACTORS: [i32; 4] = [7, 13, 11, 3];
/// Harness sample rule S2: buildings whose corner chunk has wx and wy divisible by 16, or with a level of 8 or
/// more or of -2 or less.
const S2_LATTICE_CHUNKS: i32 = 16;
const S2_TALL_LEVEL: i32 = 8;
const S2_DEEP_LEVEL: i32 = -2;

pub fn run(args: &[String]) -> Result<(), String> {
    let flags = ["--map", "--chunks", "--why", "--room-at"];
    let options = options::parse(args, DEFAULT_OUTPUT, &flags)?;
    let setting = options
        .extra
        .get("--map")
        .map_or(DEFAULT_MAP_SETTING, String::as_str);
    let found = open_map_folders(setting, &map_roots(&options)).map_err(|e| e.to_string())?;
    let grid = MetaGrid::load(found.folders);
    for problem in &grid.problems {
        eprintln!("map problem: {problem}");
    }
    let mut sprites = load_sprites(&options)?;
    let mut lines = vec![meta_line(&found.lot_directories, &grid)];
    for building in grid.listed_buildings() {
        lines.extend(building_lines(&grid, building));
    }
    let mut cells: Vec<(i32, i32)> = grid.cells.keys().copied().collect();
    cells.sort_by_key(|c| (c.1, c.0));
    lines.extend(cells.iter().map(|&c| cell_line(&grid, c)));
    let chunks = match options.extra.get("--chunks") {
        Some(list) => listed_chunks(list, options.extra.get("--why"))?,
        None => sample_chunks(&grid),
    };
    let mut problems = 0;
    for (&(wy, wx), why) in &chunks {
        let created = create_chunk(&grid, &mut sprites, (wx, wy));
        problems += created.problems.len();
        lines.extend(chunk_lines(&grid, &sprites, (wx, wy), why, &created));
    }
    if let Some(list) = options.extra.get("--room-at") {
        for square in parse_triples(list)? {
            lines.push(room_at_line(&grid, square));
        }
    }
    write_lines(&options.output, lines.iter().map(String::as_str))?;
    eprintln!(
        "probe maps: {} lines ({} cells, {} listed buildings, {} chunks, {problems} chunk problems) written to {}",
        lines.len(),
        grid.cells.len(),
        grid.building_list.len(),
        chunks.len(),
        options.output.display()
    );
    Ok(())
}

/// D5: the mods' map folders first (later mods first), then the install's.
fn map_roots(options: &ProbeOptions) -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = options
        .mod_folders()
        .iter()
        .rev()
        .flat_map(|m| {
            MOD_CONTENT_FOLDERS
                .iter()
                .map(move |c| maps_root(&m.join(c)))
        })
        .collect();
    roots.push(maps_root(&options.install));
    roots
}

/// The sprite name table of the install and the mods (tile-definitions).
fn load_sprites(options: &ProbeOptions) -> Result<TileSprites, String> {
    let entities = read_entity_sprites(&script_sources(&options.install, &options.mods))
        .map_err(|e| e.to_string())?;
    let folders: Vec<PathBuf> = options
        .mod_folders()
        .iter()
        .map(|f| f.join(MOD_CONTENT_FOLDERS[0]))
        .collect();
    let mut problems = Vec::new();
    let mods = mod_tile_files(&folders, &mut problems);
    let table = load_sprite_table(&stock_tile_files(&options.install), &mods, &entities);
    Ok(TileSprites::new(table.sprites))
}

/// Sample rules S1, S2, keyed (wy, wx) so they are created in that order, with the first rule that picked each.
fn sample_chunks(grid: &MetaGrid) -> BTreeMap<(i32, i32), String> {
    let mut chunks = BTreeMap::new();
    let [a, b, c, d] = S1_FACTORS;
    for &(cx, cy) in grid.cells.keys() {
        if (cx + cy).rem_euclid(2) == 0 {
            let wx = cx * CELL_CHUNKS + (a * cx + b * cy).rem_euclid(CELL_CHUNKS);
            let wy = cy * CELL_CHUNKS + (c * cx + d * cy).rem_euclid(CELL_CHUNKS);
            chunks.entry((wy, wx)).or_insert_with(|| "S1".to_owned());
        }
    }
    for building in grid.listed_buildings().filter(|b| !b.basement) {
        let bounds = building.bounds;
        let on_lattice = chunk_of(bounds.x).rem_euclid(S2_LATTICE_CHUNKS) == 0
            && chunk_of(bounds.y).rem_euclid(S2_LATTICE_CHUNKS) == 0;
        let tall = building.max_level >= S2_TALL_LEVEL || building.min_level <= S2_DEEP_LEVEL;
        if !(on_lattice || tall) {
            continue;
        }
        let why = if tall { "S2tall" } else { "S2" };
        for wy in chunk_of(bounds.y)..=chunk_of(bounds.y2 - 1) {
            for wx in chunk_of(bounds.x)..=chunk_of(bounds.x2 - 1) {
                chunks.entry((wy, wx)).or_insert_with(|| why.to_owned());
            }
        }
    }
    chunks
}

/// `--chunks "WX,WY ..."`, keyed (wy, wx), each with the `--why` label (default `listed`).
fn listed_chunks(list: &str, why: Option<&String>) -> Result<BTreeMap<(i32, i32), String>, String> {
    let why = why.map_or("listed", String::as_str);
    let mut chunks = BTreeMap::new();
    for word in list.split_whitespace() {
        let numbers = parse_numbers(word)?;
        let [wx, wy] = numbers[..] else {
            return Err(format!("chunk {word} is not WX,WY"));
        };
        let chunk: ChunkPos = (wx, wy);
        chunks.insert((chunk.1, chunk.0), why.to_owned());
    }
    Ok(chunks)
}

/// `--room-at "X,Y,Z ..."`.
fn parse_triples(list: &str) -> Result<Vec<(i32, i32, i32)>, String> {
    list.split_whitespace()
        .map(|word| match parse_numbers(word)?[..] {
            [x, y, z] => Ok((x, y, z)),
            _ => Err(format!("square {word} is not X,Y,Z")),
        })
        .collect()
}

fn parse_numbers(word: &str) -> Result<Vec<i32>, String> {
    word.split(',')
        .map(|n| {
            n.trim()
                .parse()
                .map_err(|_| format!("{word}: {n} is not a number"))
        })
        .collect()
}

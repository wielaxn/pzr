//! The line formats of probe `maps` (`tools/parity/map_files/README.md`, "Engine output format").

use pz_data::maps::grid::{CELL_CHUNKS, CELL_SQUARES, CHUNK_SQUARES, CHUNKS_PER_CELL};
use pz_data::maps::objects::{CreatedChunk, MapObject, TileSprites};
use pz_data::maps::{Building, MetaGrid, Room, chunk_intensity};

use crate::json;

/// A JSON object from field names and encoded values, in order.
fn object(fields: &[(&str, String)]) -> String {
    let fields: Vec<(String, String)> = fields
        .iter()
        .map(|(k, v)| ((*k).to_owned(), v.clone()))
        .collect();
    json::object(&fields)
}

fn id_text(id: i64) -> String {
    json::string(&id.to_string())
}

fn id_list(ids: impl Iterator<Item = i64>) -> String {
    json::array(&ids.map(id_text).collect::<Vec<_>>())
}

/// The meta line.
pub fn meta_line(lot_directories: &[String], grid: &MetaGrid) -> String {
    let names: Vec<String> = lot_directories.iter().map(|n| json::string(n)).collect();
    object(&[
        ("kind", json::string("meta")),
        ("lot_directories", json::array(&names)),
        ("cell_squares", CELL_SQUARES.to_string()),
        ("chunk_squares", CHUNK_SQUARES.to_string()),
        ("cell_chunks", CELL_CHUNKS.to_string()),
        ("cells", grid.cells.len().to_string()),
        ("buildings", grid.building_list.len().to_string()),
    ])
}

/// A cell line: counts (R7) and the 1024 intensities (Z2), chunk index lx + 32 ly.
pub fn cell_line(grid: &MetaGrid, cell: (i32, i32)) -> String {
    let meta = &grid.cells[&cell];
    let mut intensity = String::with_capacity(CHUNKS_PER_CELL * 2);
    for i in 0..CHUNKS_PER_CELL as i32 {
        let value = chunk_intensity(grid, cell, (i % CELL_CHUNKS, i / CELL_CHUNKS));
        intensity.push_str(&format!("{value:02x}"));
    }
    object(&[
        ("kind", json::string("cell")),
        ("x", cell.0.to_string()),
        ("y", cell.1.to_string()),
        ("rooms", meta.room_count.to_string()),
        ("buildings", meta.buildings.len().to_string()),
        ("intensity", json::string(&intensity)),
    ])
}

/// A building line and the lines of its rooms and outside areas (R1 to R3, H4).
pub fn building_lines(grid: &MetaGrid, building: &Building) -> Vec<String> {
    let ids = |rooms: &[usize]| id_list(rooms.iter().map(|&r| grid.rooms[r].id));
    let b = building.bounds;
    let mut lines = vec![object(&[
        ("kind", json::string("building")),
        ("id", id_text(building.id)),
        ("x", b.x.to_string()),
        ("y", b.y.to_string()),
        ("x2", b.x2.to_string()),
        ("y2", b.y2.to_string()),
        ("min_level", building.min_level.to_string()),
        ("max_level", building.max_level.to_string()),
        ("basement", building.basement.to_string()),
        ("rooms", ids(&building.rooms)),
        ("emptyoutside", ids(&building.empty_outside)),
    ])];
    for &room in building.rooms.iter().chain(&building.empty_outside) {
        lines.push(room_line(&grid.rooms[room], building.id));
    }
    lines
}

fn room_line(room: &Room, building: i64) -> String {
    let rects: Vec<String> = room
        .rects
        .iter()
        .map(|r| format!("[{},{},{},{}]", r.x, r.y, r.width, r.height))
        .collect();
    let objects: Vec<String> = room
        .meta_object_offsets()
        .iter()
        .map(|(t, x, y)| format!("[{t},{x},{y}]"))
        .collect();
    let b = room.bounds;
    object(&[
        ("kind", json::string("room")),
        ("id", id_text(room.id)),
        ("name", json::string(&room.name)),
        ("level", room.level.to_string()),
        ("rects", json::array(&rects)),
        ("x", b.x.to_string()),
        ("y", b.y.to_string()),
        ("x2", b.x2.to_string()),
        ("y2", b.y2.to_string()),
        ("area", room.area.to_string()),
        ("emptyoutside", room.empty_outside.to_string()),
        ("building", id_text(building)),
        ("objects", json::array(&objects)),
    ])
}

/// The chunk line and the lines of its squares that hold objects (R4 for each square's room).
pub fn chunk_lines(
    grid: &MetaGrid,
    sprites: &TileSprites,
    (wx, wy): (i32, i32),
    why: &str,
    chunk: &CreatedChunk,
) -> Vec<String> {
    let levels = chunk.squares.keys().map(|k| k.0).chain([0]);
    let empty = chunk
        .squares
        .values()
        .filter(|s| s.objects.is_empty())
        .count();
    let mut lines = vec![object(&[
        ("kind", json::string("chunk")),
        ("wx", wx.to_string()),
        ("wy", wy.to_string()),
        ("why", json::string(why)),
        ("loaded", "true".to_owned()),
        ("min_level", levels.clone().min().unwrap_or(0).to_string()),
        ("max_level", levels.max().unwrap_or(0).to_string()),
        ("empty_squares", empty.to_string()),
    ])];
    for (&(z, lx, ly), square) in &chunk.squares {
        if square.objects.is_empty() {
            continue;
        }
        let (x, y) = (
            wx * CHUNK_SQUARES + i32::from(lx),
            wy * CHUNK_SQUARES + i32::from(ly),
        );
        let room = grid
            .room_at(x, y, z)
            .map_or("-1".to_owned(), |r| r.id.to_string());
        let objects: Vec<String> = square
            .objects
            .iter()
            .map(|o| object_json(sprites, o))
            .collect();
        lines.push(object(&[
            ("kind", json::string("square")),
            ("x", x.to_string()),
            ("y", y.to_string()),
            ("z", z.to_string()),
            ("room", json::string(&room)),
            ("objects", json::array(&objects)),
        ]));
    }
    lines
}

/// One object: shown sprite, kind, placed tile when different, attached sprites, containers, special flag.
fn object_json(sprites: &TileSprites, placed: &MapObject) -> String {
    let shown = sprites.name(placed.visible_sprite());
    let mut fields = vec![
        ("s", json::string(shown)),
        ("t", json::string(placed.kind.lua_name())),
    ];
    let tile = sprites.name(placed.tile);
    if tile != shown {
        fields.push(("tile", json::string(tile)));
    }
    if !placed.attached.is_empty() {
        let names: Vec<String> = placed
            .attached
            .iter()
            .map(|&a| json::string(sprites.name(a)))
            .collect();
        fields.push(("a", json::array(&names)));
    }
    if !placed.containers.is_empty() {
        let kinds: Vec<String> = placed.containers.iter().map(|c| json::string(c)).collect();
        fields.push(("c", json::array(&kinds)));
    }
    if placed.special {
        fields.push(("sp", "true".to_owned()));
    }
    object(&fields)
}

/// A `roomat` line (experiment E21): the room of a square (R4).
pub fn room_at_line(grid: &MetaGrid, (x, y, z): (i32, i32, i32)) -> String {
    let room = grid
        .room_at(x, y, z)
        .map_or("-1".to_owned(), |r| r.id.to_string());
    object(&[
        ("kind", json::string("roomat")),
        ("x", x.to_string()),
        ("y", y.to_string()),
        ("z", z.to_string()),
        ("room", json::string(&room)),
    ])
}

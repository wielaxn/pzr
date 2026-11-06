//! The line formats of probe `maps` (`tools/parity/map_files/README.md`, "Engine output format").

use pz_data_maps::grid::{CELL_CHUNKS, CELL_SQUARES, CHUNK_SQUARES, CHUNKS_PER_CELL};
use pz_data_maps::{Building, MetaGrid, Room, chunk_intensity};

use pz_probe_kit::ordered::Json;
use pz_world::objects::{CreatedChunk, MapObject, TileSprites};

fn id_text(id: i64) -> Json {
	Json::text(id.to_string())
}

fn id_list(ids: impl Iterator<Item = i64>) -> Json {
	Json::array(ids.map(id_text))
}

/// The meta line.
pub fn meta_line(lot_directories: &[String], grid: &MetaGrid) -> String {
	let names: Vec<Json> = lot_directories.iter().map(Json::text).collect();
	Json::object([
		("kind", Json::text("meta")),
		("lot_directories", Json::array(names)),
		("cell_squares", Json::from(CELL_SQUARES)),
		("chunk_squares", Json::from(CHUNK_SQUARES)),
		("cell_chunks", Json::from(CELL_CHUNKS)),
		("cells", Json::from(grid.cells.len())),
		("buildings", Json::from(grid.building_list.len())),
	])
	.line()
}

/// A cell line: counts (R7) and the 1024 intensities (Z2), chunk index lx + 32 ly.
pub fn cell_line(grid: &MetaGrid, cell: (i32, i32)) -> String {
	let meta = &grid.cells[&cell];
	let mut intensity = String::with_capacity(CHUNKS_PER_CELL * 2);
	for i in 0..CHUNKS_PER_CELL as i32 {
		let value = chunk_intensity(grid, cell, (i % CELL_CHUNKS, i / CELL_CHUNKS));
		intensity.push_str(&format!("{value:02x}"));
	}
	Json::object([
		("kind", Json::text("cell")),
		("x", Json::from(cell.0)),
		("y", Json::from(cell.1)),
		("rooms", Json::from(meta.room_count)),
		("buildings", Json::from(meta.buildings.len())),
		("intensity", Json::text(&intensity)),
	])
	.line()
}

/// A building line and the lines of its rooms and outside areas (R1 to R3, H4).
pub fn building_lines(grid: &MetaGrid, building: &Building) -> Vec<String> {
	let ids = |rooms: &[usize]| id_list(rooms.iter().map(|&r| grid.rooms[r].id));
	let b = building.bounds;
	let mut lines = vec![
		Json::object([
			("kind", Json::text("building")),
			("id", id_text(building.id)),
			("x", Json::from(b.x)),
			("y", Json::from(b.y)),
			("x2", Json::from(b.x2)),
			("y2", Json::from(b.y2)),
			("min_level", Json::from(building.min_level)),
			("max_level", Json::from(building.max_level)),
			("basement", Json::from(building.basement)),
			("rooms", ids(&building.rooms)),
			("emptyoutside", ids(&building.empty_outside)),
		])
		.line(),
	];
	for &room in building.rooms.iter().chain(&building.empty_outside) {
		lines.push(room_line(&grid.rooms[room], building.id));
	}
	lines
}

fn room_line(room: &Room, building: i64) -> String {
	let rects = room.rects.iter().map(|r| {
		Json::array([
			Json::from(r.x),
			Json::from(r.y),
			Json::from(r.width),
			Json::from(r.height),
		])
	});
	let objects = room
		.meta_object_offsets()
		.into_iter()
		.map(|(t, x, y)| Json::array([Json::from(t), Json::from(x), Json::from(y)]));
	let b = room.bounds;
	Json::object([
		("kind", Json::text("room")),
		("id", id_text(room.id)),
		("name", Json::text(&room.name)),
		("level", Json::from(room.level)),
		("rects", Json::array(rects)),
		("x", Json::from(b.x)),
		("y", Json::from(b.y)),
		("x2", Json::from(b.x2)),
		("y2", Json::from(b.y2)),
		("area", Json::from(room.area)),
		("emptyoutside", Json::from(room.empty_outside)),
		("building", id_text(building)),
		("objects", Json::array(objects)),
	])
	.line()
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
	let mut lines = vec![
		Json::object([
			("kind", Json::text("chunk")),
			("wx", Json::from(wx)),
			("wy", Json::from(wy)),
			("why", Json::text(why)),
			("loaded", Json::from(true)),
			("min_level", Json::from(levels.clone().min().unwrap_or(0))),
			("max_level", Json::from(levels.max().unwrap_or(0))),
			("empty_squares", Json::from(empty)),
		])
		.line(),
	];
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
		let objects: Vec<Json> = square
			.objects
			.iter()
			.map(|o| object_json(sprites, o))
			.collect();
		lines.push(
			Json::object([
				("kind", Json::text("square")),
				("x", Json::from(x)),
				("y", Json::from(y)),
				("z", Json::from(z)),
				("room", Json::text(&room)),
				("objects", Json::array(objects)),
			])
			.line(),
		);
	}
	lines
}

/// One object: shown sprite, kind, placed tile when different, attached sprites, containers, special flag.
fn object_json(sprites: &TileSprites, placed: &MapObject) -> Json {
	let shown = sprites.name(placed.visible_sprite());
	let mut fields = vec![
		("s", Json::text(shown)),
		("t", Json::text(placed.kind.lua_name())),
	];
	let tile = sprites.name(placed.tile);
	if tile != shown {
		fields.push(("tile", Json::text(tile)));
	}
	if !placed.attached.is_empty() {
		let names: Vec<Json> = placed
			.attached
			.iter()
			.map(|&a| Json::text(sprites.name(a)))
			.collect();
		fields.push(("a", Json::array(names)));
	}
	if !placed.containers.is_empty() {
		let kinds: Vec<Json> = placed.containers.iter().map(Json::text).collect();
		fields.push(("c", Json::array(kinds)));
	}
	if placed.special {
		fields.push(("sp", Json::from(true)));
	}
	Json::object(fields)
}

/// A `roomat` line (experiment E21): the room of a square (R4).
pub fn room_at_line(grid: &MetaGrid, (x, y, z): (i32, i32, i32)) -> String {
	let room = grid
		.room_at(x, y, z)
		.map_or("-1".to_owned(), |r| r.id.to_string());
	Json::object([
		("kind", Json::text("roomat")),
		("x", Json::from(x)),
		("y", Json::from(y)),
		("z", Json::from(z)),
		("room", Json::text(&room)),
	])
	.line()
}

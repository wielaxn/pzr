//! Probe lines for the collision summaries `chunkdata_X_Y.bin` (harness `map_extras`; spec
//! `spec/data/map-files.md` K1, K2): one line per cell.

use std::path::Path;

use pz_data_maps::grid::collision_file_name;
use pz_data_maps::{ChunkCollision, MapFolder, read_collision_summary};
use pz_probe_kit::ordered::Json;

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

pub fn lines(folder_name: &str, folder_path: &Path) -> Result<Vec<String>, String> {
	let mut cells = MapFolder::open(folder_name, folder_path)
		.map_err(|e| e.to_string())?
		.cells;
	cells.sort_by_key(|c| (c.1, c.0));
	let mut out = Vec::new();
	for cell in cells {
		let Ok(bytes) = std::fs::read(folder_path.join(collision_file_name(cell))) else {
			continue;
		};
		let line = match read_collision_summary(&bytes) {
			Ok(summary) => {
				let mut kinds = [0usize; 6];
				let mut hash = FNV_OFFSET;
				for chunk in &summary.chunks {
					match chunk {
						ChunkCollision::Uniform(kind) => kinds[usize::from(*kind)] += 1,
						ChunkCollision::Mixed(squares) => {
							kinds[2] += 1;
							hash = squares
								.iter()
								.fold(hash, |h, &b| (h ^ u64::from(b)).wrapping_mul(FNV_PRIME));
						}
					}
				}
				Json::object([
					("kind", Json::text("collision")),
					("x", Json::from(cell.0)),
					("y", Json::from(cell.1)),
					("version", Json::from(summary.version)),
					("kinds", Json::array(kinds.map(Json::from))),
					("mixed_hash", Json::text(format!("{hash:016x}"))),
					("trailing", Json::from(summary.trailing_bytes)),
				])
			}
			Err(error) => Json::object([
				("kind", Json::text("collision")),
				("x", Json::from(cell.0)),
				("y", Json::from(cell.1)),
				("error", Json::text(&error.message)),
			]),
		};
		out.push(line.line());
	}
	Ok(out)
}

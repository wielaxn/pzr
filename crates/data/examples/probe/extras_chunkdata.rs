//! Probe lines for the collision summaries `chunkdata_X_Y.bin` (harness `map_extras`; spec
//! `spec/data/map-files.md` K1, K2): one line per cell.

use std::path::Path;

use pz_data::maps::grid::collision_file_name;
use pz_data::maps::{ChunkCollision, MapFolder, read_collision_summary};
use pz_probe_kit::json;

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
				json::object(&[
					("kind".into(), json::string("collision")),
					("x".into(), cell.0.to_string()),
					("y".into(), cell.1.to_string()),
					("version".into(), summary.version.to_string()),
					("kinds".into(), json::array(&kinds.map(|k| k.to_string()))),
					("mixed_hash".into(), json::string(&format!("{hash:016x}"))),
					("trailing".into(), summary.trailing_bytes.to_string()),
				])
			}
			Err(error) => json::object(&[
				("kind".into(), json::string("collision")),
				("x".into(), cell.0.to_string()),
				("y".into(), cell.1.to_string()),
				("error".into(), json::string(&error.message)),
			]),
		};
		out.push(line);
	}
	Ok(out)
}

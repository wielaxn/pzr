//! Could-see and can-see flags read from a golden screenshot run's sidecar (`--stock-sight DIR`), so the cut-away rules can be checked
//! apart from the sight model.

use std::path::Path;

use pz_render_shared::types::picture_request::SeenList;
use pz_render_shared::world::{GivenSight, ModelledSightWithGivenCanSee};

const CAN_SEE_FLAG: i64 = 2;
const COULD_SEE_FLAG: i64 = 4;
const SEEN_FLAG: i64 = 8;

/// The flags of the squares the sidecar `<shot>.json` of the run lists.
pub fn read(
	run_dir: &Path,
	shot_name: &str,
) -> Result<GivenSight, String> {
	let path = run_dir.join(format!("{shot_name}.json"));
	let text = std::fs::read_to_string(&path)
		.map_err(|e| format!("cannot read {}: {e}", path.display()))?;
	let sidecar: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
	let rows = sidecar["visibility"]["squares"]
		.as_array()
		.ok_or_else(|| format!("{} lists no squares", path.display()))?;
	let mut flags = std::collections::HashMap::new();
	for row in rows {
		let number = |i: usize| row[i].as_i64().unwrap_or(0);
		let bits = number(3);
		let can = bits & CAN_SEE_FLAG != 0;
		let could = can || bits & COULD_SEE_FLAG != 0;
		flags.insert((number(0) as i32, number(1) as i32, number(2) as i32), (could, can));
	}
	Ok(GivenSight(flags))
}

/// The squares the stock was looking at (flag can-see) in a shot, from the first of the runs that holds its sidecar.
pub fn read_can_see(
	run_dirs: &[std::path::PathBuf],
	shot_name: &str,
) -> Result<ModelledSightWithGivenCanSee, String> {
	let run_dir = run_dirs
		.iter()
		.find(|dir| dir.join(format!("{shot_name}.json")).exists())
		.ok_or_else(|| format!("no --stock-can-see run holds {shot_name}.json"))?;
	let given = read(run_dir, shot_name)?;
	let can_see =
		given.0.into_iter().filter(|(_, (_, can))| *can).map(|(place, _)| place).collect();
	Ok(ModelledSightWithGivenCanSee(can_see))
}

/// The squares a golden shot listed and which of them the game had seen (flag 8), from the first of the runs that holds its sidecar.
/// A shot no run holds has none: the memory is then the picture's own.
pub fn read_seen(
	run_dirs: &[std::path::PathBuf],
	shot_name: &str,
) -> Result<Option<SeenList>, String> {
	let Some(run_dir) = run_dirs.iter().find(|dir| dir.join(format!("{shot_name}.json")).exists())
	else {
		return Ok(None);
	};
	let path = run_dir.join(format!("{shot_name}.json"));
	let text = std::fs::read_to_string(&path)
		.map_err(|e| format!("cannot read {}: {e}", path.display()))?;
	let sidecar: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
	let rows = sidecar["visibility"]["squares"]
		.as_array()
		.ok_or_else(|| format!("{} lists no squares", path.display()))?;
	let mut list = SeenList::default();
	for row in rows {
		let number = |i: usize| row[i].as_i64().unwrap_or(0);
		let place = (number(0) as i32, number(1) as i32, number(2) as i32);
		list.listed.insert(place);
		if number(3) & SEEN_FLAG != 0 {
			list.seen.insert(place);
		}
	}
	Ok(Some(list))
}

//! The curtains a golden screenshot run found drawn shut (`--stock-curtains DIR`): a world starts with some curtains shut, which the map does not
//! say, so a picture of the same place draws them as the stock's picture did.

use std::path::PathBuf;

use pz_render_shared::scene::Shot;

/// What the listing of an object says about a curtain that is shut: the object's list entry ends with this.
const SHUT_MARK: &str = "#op=0";
/// The sheets that hold curtains.
const CURTAIN_SHEET: &str = "fixtures_windows_curtains_";

/// The square a shut curtain is on and the picture it shows.
pub type ShutCurtain = ((i32, i32, i32), String);

/// The curtains the first golden run that holds the shot's sidecar listed as shut: the square and the picture each shows.
pub fn shut_curtains_of(
	shot: &Shot,
	run_dirs: &[PathBuf],
) -> Result<Vec<ShutCurtain>, String> {
	let Some(dir) =
		run_dirs.iter().find(|dir| dir.join(format!("{}.json", shot.shot_name)).exists())
	else {
		return Ok(Vec::new());
	};
	let path = dir.join(format!("{}.json", shot.shot_name));
	let text = std::fs::read_to_string(&path)
		.map_err(|e| format!("cannot read {}: {e}", path.display()))?;
	let sidecar: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
	let mut shut = Vec::new();
	for row in sidecar["visibility"]["squares"].as_array().into_iter().flatten() {
		let number = |i: usize| row[i].as_i64().unwrap_or(0) as i32;
		let listing = row[7].as_str().unwrap_or_default();
		for entry in listing.split('|').filter(|entry| entry.starts_with(CURTAIN_SHEET)) {
			if !entry.ends_with(SHUT_MARK) {
				continue;
			}
			let picture = entry.split(':').next().unwrap_or_default();
			shut.push(((number(0), number(1), number(2)), picture.to_owned()));
		}
	}
	Ok(shut)
}

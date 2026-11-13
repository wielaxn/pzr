//! The state of the light switches a golden screenshot run recorded (`--stock-lights DIR`): the picture's lamps and room lights are then as
//! the stock's were, whatever its world rolled.

use std::path::PathBuf;

use pz_render_shared::scene::Shot;

/// The shot with the switch states of the first golden run that holds its sidecar; as it is when no run does.
pub fn with_stock_switches(
	shot: &Shot,
	run_dirs: &[PathBuf],
) -> Result<Shot, String> {
	let mut shot = shot.clone();
	shot.rooms_start_dark = !run_dirs.is_empty();
	let Some(dir) =
		run_dirs.iter().find(|dir| dir.join(format!("{}.json", shot.shot_name)).exists())
	else {
		return Ok(shot);
	};
	let path = dir.join(format!("{}.json", shot.shot_name));
	let text = std::fs::read_to_string(&path)
		.map_err(|e| format!("cannot read {}: {e}", path.display()))?;
	let sidecar: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
	for row in sidecar["visibility"]["lights"].as_array().into_iter().flatten() {
		let number = |i: usize| row[i].as_i64().unwrap_or(0) as i32;
		let activated = row[4].as_i64().unwrap_or(0) != 0;
		shot.switch_states.insert((number(0), number(1), number(2)), activated);
	}
	Ok(shot)
}

/// The shot with the vertex colours of the first golden run that holds its sidecar and lists them (the squares' ninth field).
pub fn with_stock_vertices(
	shot: &Shot,
	run_dirs: &[PathBuf],
) -> Result<Shot, String> {
	let mut shot = shot.clone();
	let Some(dir) =
		run_dirs.iter().find(|dir| dir.join(format!("{}.json", shot.shot_name)).exists())
	else {
		return Ok(shot);
	};
	let path = dir.join(format!("{}.json", shot.shot_name));
	let text = std::fs::read_to_string(&path)
		.map_err(|e| format!("cannot read {}: {e}", path.display()))?;
	let sidecar: serde_json::Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
	for row in sidecar["visibility"]["squares"].as_array().into_iter().flatten() {
		let Some(listed) = row.get(8).and_then(|list| list.as_array()) else {
			continue;
		};
		if listed.len() != 8 {
			continue;
		}
		let mut packed = [0u32; 8];
		for (slot, value) in packed.iter_mut().zip(listed) {
			*slot = value.as_i64().unwrap_or(0) as u32;
		}
		let number = |i: usize| row[i].as_i64().unwrap_or(0) as i32;
		shot.stock_vertices.insert((number(0), number(1), number(2)), packed);
	}
	Ok(shot)
}

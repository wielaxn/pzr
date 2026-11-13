//! The climate numbers a golden screenshot run recorded (`--stock-climate DIR`): the picture's sky light and the ambient of the sprites that
//! force it are then those the stock's picture had, whatever the weather of its world was.

use std::path::PathBuf;

use pz_render_shared::scene::{GlobalLightOverride, Shot};

const AMBIENT: &str = "FLOAT_AMBIENT";
const NIGHT_STRENGTH: &str = "FLOAT_NIGHT_STRENGTH";
const DAYLIGHT_STRENGTH: &str = "FLOAT_DAYLIGHT_STRENGTH";
const DESATURATION: &str = "FLOAT_DESATURATION";

/// The shot with the climate numbers of the first golden run that holds its sidecar; the shot as it is when no run does or the sidecar
/// lists no camera.
pub fn with_stock_climate(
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
	let camera = &sidecar["projection"]["camera"];
	let daylight = camera["daylight"].as_f64();
	let mut set = |name: &str, value: Option<f64>| {
		if let Some(value) = value {
			shot.climate.insert(name.to_owned(), value);
		}
	};
	set(AMBIENT, camera["ambient"].as_f64().or(daylight));
	set(DAYLIGHT_STRENGTH, daylight);
	set(NIGHT_STRENGTH, camera["night"].as_f64());
	set(DESATURATION, camera["desaturation"].as_f64());
	if let Some(ext) = camera["colours"]["globalColour"]["ext"].as_array() {
		let number = |i: usize| ext.get(i).and_then(serde_json::Value::as_f64);
		if let (Some(red), Some(green), Some(blue), Some(alpha)) =
			(number(0), number(1), number(2), number(3))
		{
			shot.global_light = Some(GlobalLightOverride {
				exterior: [red, green, blue],
				exterior_alpha: alpha,
			});
		}
	}
	Ok(shot)
}

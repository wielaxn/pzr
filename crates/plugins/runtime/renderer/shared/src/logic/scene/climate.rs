//! What a scene file says about the climate's light: the float overrides of the climate manager (`climate`, kept as a map of numbers) and the
//! colour of the global light (`climate_colours`, docs/dev/tool-formats.md section 1.1).

use serde_json::{Map, Value};

use super::SceneError;

/// The key that holds the colour overrides, and the colour of the global light in it.
const COLOURS_KEY: &str = "climate_colours";
const GLOBAL_LIGHT_KEY: &str = "COLOR_GLOBAL_LIGHT";
/// The alpha of an overridden colour when the scene names none: the oracle's override sets the colour at full alpha (`lighting.md` Li11: the
/// game's own night put back by an override with alpha 1 read 32, not 47).
const DEFAULT_ALPHA: f64 = 1.0;

/// The outdoor colour of the climate's global light that a scene sets by script, with its alpha.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlobalLightOverride {
	/// Red, green and blue of the exterior colour.
	pub exterior: [f64; 3],
	pub exterior_alpha: f64,
}

/// The exterior colour override of a scene or a phase: `climate_colours.COLOR_GLOBAL_LIGHT.ext` as three numbers and `alpha` as the exterior
/// and interior alpha (only the first is read: the interior colour moves no square, `lighting-sky.md` LS4). `None` when the map names none.
pub fn read_global_light(
	map: &Map<String, Value>
) -> Result<Option<GlobalLightOverride>, SceneError> {
	let Some(light) = map.get(COLOURS_KEY).and_then(|colours| colours.get(GLOBAL_LIGHT_KEY)) else {
		return Ok(None);
	};
	let Some(exterior) = light.get("ext") else {
		return Ok(None);
	};
	let numbers = |value: &Value, what: &str| -> Result<Vec<f64>, SceneError> {
		value
			.as_array()
			.map(|items| items.iter().filter_map(Value::as_f64).collect::<Vec<_>>())
			.ok_or_else(|| {
				SceneError::new(format!(
					"`{COLOURS_KEY}.{GLOBAL_LIGHT_KEY}.{what}` is a list of numbers"
				))
			})
	};
	let colour = numbers(exterior, "ext")?;
	let [red, green, blue] = colour[..] else {
		return Err(SceneError::new(format!(
			"`{COLOURS_KEY}.{GLOBAL_LIGHT_KEY}.ext` has three numbers"
		)));
	};
	let alpha = match light.get("alpha") {
		Some(value) => numbers(value, "alpha")?.first().copied().unwrap_or(DEFAULT_ALPHA),
		None => DEFAULT_ALPHA,
	};
	Ok(Some(GlobalLightOverride {
		exterior: [red, green, blue],
		exterior_alpha: alpha,
	}))
}

#[cfg(test)]
mod tests {
	use super::*;

	fn read(text: &str) -> Option<GlobalLightOverride> {
		let Value::Object(map) = serde_json::from_str::<Value>(text).unwrap() else {
			panic!("an object");
		};
		read_global_light(&map).unwrap()
	}

	#[test]
	fn the_exterior_colour_and_its_alpha_are_read() {
		let text = r#"{"climate_colours": {"COLOR_GLOBAL_LIGHT": {"ext": [0.31, 0.31, 0.31], "int": [0.1, 0.1, 0.4], "alpha": [0.8, 0.4]}}}"#;
		let light = read(text).unwrap();
		assert_eq!(light.exterior, [0.31, 0.31, 0.31]);
		assert_eq!(light.exterior_alpha, 0.8);
	}

	#[test]
	fn a_colour_without_an_alpha_is_set_at_full_alpha() {
		let text =
			r#"{"climate_colours": {"COLOR_GLOBAL_LIGHT": {"ext": [1, 0, 0], "int": [1, 1, 1]}}}"#;
		assert_eq!(read(text).unwrap().exterior_alpha, 1.0);
	}

	#[test]
	fn a_scene_without_colours_overrides_nothing() {
		assert_eq!(read(r#"{"climate": {"FLOAT_AMBIENT": 0.5}}"#), None);
	}
}

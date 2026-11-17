//! The kind of sprite drawn at every pixel of a picture (`--classes`), and the light of every floor tile (`--light-dump`): what
//! `tools/parity/render_scene/lit_metrics.py` splits its errors by.
//!
//! The classes picture is the world pass of the same frame with every sprite's light replaced by a grey that names its kind, so depth and alpha
//! decide which kind shows at a pixel, as they decide the colour. Before the final pass: the greys are exact.

use std::path::Path;

use pz_render_shared::frame::{Frame, TileDraw};
use pz_render_shared::lighting::{Light, LightRole, LightShape, SpriteLight};
use pz_render_vanilla::TileRenderer;

/// The grey a class is drawn with: its number times this.
const CLASS_STEP: u8 = 32;

/// The classes the metrics script names: 0 is the background.
fn class_of(draw: &TileDraw) -> u8 {
	if draw.lamp_glow {
		6
	} else if draw.quad.tree.is_some() {
		4
	} else if draw.ground_cover_writes_no_depth {
		5
	} else {
		match draw.quad.light.role {
			LightRole::Floor => 1,
			LightRole::Wall => 2,
			LightRole::Object => 3,
		}
	}
}

/// Writes `<shot>.classes.png`.
pub fn write_classes(
	frame: &Frame,
	renderer: &TileRenderer,
	path: &Path,
) -> Result<(), String> {
	let mut classed = frame.clone();
	classed.vision_shadow = None;
	whiten(&mut classed.atlas.rgba);
	for later in &mut classed.later_atlases {
		whiten(&mut later.atlas.rgba);
	}
	for draw in &mut classed.draws {
		let class = class_of(draw);
		draw.quad.light = SpriteLight::uniform(Light::grey(class * CLASS_STEP));
		draw.quad.tree = None;
	}
	let picture = renderer.render_world_pass(&classed).map_err(|e| e.to_string())?;
	crate::shot_run::write_picture(path, &picture)?;
	Ok(())
}

/// Every colour of the atlas becomes white and keeps its alpha, so a sprite's colour in the picture is its light alone.
fn whiten(rgba: &mut [u8]) {
	for pixel in rgba.as_chunks_mut::<4>().0 {
		pixel[..3].fill(255);
	}
}

/// Writes `<shot>.floors.json`: for each floor sprite the top left of its tile's diamond in picture pixels and its four vertex colours.
pub fn write_floor_lights(
	frame: &Frame,
	path: &Path,
) -> Result<(), String> {
	let rows: Vec<serde_json::Value> = frame
		.draws
		.iter()
		.filter_map(|draw| match draw.quad.light.shape {
			LightShape::Diamond {
				top_left,
			} => Some(serde_json::json!({
				"x": top_left.0, "y": top_left.1, "level": draw.level,
				"corners": draw.quad.light.corners.map(|c| [c.red, c.green, c.blue]),
			})),
			LightShape::Rectangle
			| LightShape::SplitRectangle {
				..
			} => None,
		})
		.collect();
	let text = serde_json::to_string(&rows).map_err(|e| e.to_string())?;
	std::fs::write(path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

/// The levels a dump looks at.
const MOST_LEVELS: i32 = 8;

/// Writes `<shot>.lights.json`: the colour of every square the light grids hold, as `[x, y, level, red, green, blue]` rows.
pub fn write_square_colours(
	frame: &Frame,
	path: &Path,
) -> Result<(), String> {
	let Some(lights) = &frame.square_lights else {
		return Ok(());
	};
	let rows: Vec<serde_json::Value> = (0..MOST_LEVELS)
		.flat_map(|level| {
			lights
				.colours_of_level(level)
				.into_iter()
				.map(move |((x, y), c)| serde_json::json!([x, y, level, c.red, c.green, c.blue]))
		})
		.collect();
	let text = serde_json::to_string(&rows).map_err(|e| e.to_string())?;
	std::fs::write(path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

/// Writes `<shot>.vertices.json`: the floor vertex colours then the colours at the top of the wall of every square the light grids show, as
/// `[x, y, level, [[red, green, blue] x 4 floor], [[red, green, blue] x 4 upper]]` rows.
pub fn write_square_vertices(
	frame: &Frame,
	path: &Path,
) -> Result<(), String> {
	let Some(lights) = &frame.square_lights else {
		return Ok(());
	};
	let colour = |c: &Light| [c.red, c.green, c.blue];
	let rows: Vec<serde_json::Value> = (0..MOST_LEVELS)
		.flat_map(|level| {
			lights.vertices_of_level(level).into_iter().map(move |((x, y), floor, upper)| {
				serde_json::json!([x, y, level, floor.iter().map(colour).collect::<Vec<_>>(), upper.iter().map(colour).collect::<Vec<_>>()])
			})
		})
		.collect();
	let text = serde_json::to_string(&rows).map_err(|e| e.to_string())?;
	std::fs::write(path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

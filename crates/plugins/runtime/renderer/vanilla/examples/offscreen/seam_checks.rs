//! Checks of a frame that need no stock picture: coverage seams and lamp glows under roofs (spec
//! `spec/render/final-pass.md` S1, `spec/render/draw-order.md` O2a, `spec/render/lighting.md` Li7).

use pz_render_shared::frame::{DEPTH_TEXEL_BYTES, Frame};
use pz_render_shared::output::Picture;
use pz_render_vanilla::TileRenderer;

/// The two backgrounds the world pass is cleared to; a pixel that no sprite covers completely shows them.
const DARK_BACKGROUND: [f64; 3] = [0.0, 0.0, 0.0];
const LIGHT_BACKGROUND: [f64; 3] = [1.0, 1.0, 1.0];
/// A pixel is partly covered when its colour moves with the background by more than this many levels (rounding and
/// the colour curve move it by less) and by less than this many (a pixel nothing covers moves by the whole range).
const PARTLY_COVERED_MIN_LEVELS: u8 = 3;
const UNCOVERED_MIN_LEVELS: u8 = 250;
/// A pixel differs between two pictures when a channel is off by more than this.
const CHANGED_LEVELS: u8 = 2;

/// What the checks found in one frame.
pub struct SeamChecks {
	/// Pixels a sprite covers only in part, over the loaded map's squares (a hole or a faint seam between sprites).
	pub partly_covered_pixels: u64,
	/// Pixels of lit lamp glows that show in the world picture.
	pub lamp_glow_pixels: u64,
	/// Glow pixels that show where a sprite of a higher level (a roof) covers the picture.
	pub lamp_glow_under_upper_level_pixels: u64,
}

impl SeamChecks {
	/// No check was made (a picture of the canvas path has no frame to check).
	pub fn none() -> SeamChecks {
		SeamChecks {
			partly_covered_pixels: 0,
			lamp_glow_pixels: 0,
			lamp_glow_under_upper_level_pixels: 0,
		}
	}
}

pub fn measure(
	renderer: &TileRenderer,
	frame: &Frame,
	player_level: i32,
) -> Result<SeamChecks, String> {
	let dark = renderer.render_over(frame, DARK_BACKGROUND).map_err(|e| e.to_string())?;
	let light = renderer.render_over(frame, LIGHT_BACKGROUND).map_err(|e| e.to_string())?;
	let (glow, under_upper) = lamp_glow_pixels(renderer, frame, player_level)?;
	Ok(SeamChecks {
		partly_covered_pixels: count_partly_covered(&dark, &light),
		lamp_glow_pixels: glow,
		lamp_glow_under_upper_level_pixels: under_upper,
	})
}

fn count_partly_covered(
	dark: &Picture,
	light: &Picture,
) -> u64 {
	dark.rgba
		.as_chunks::<4>()
		.0
		.iter()
		.zip(light.rgba.as_chunks::<4>().0)
		.filter(|(a, b)| {
			let moved = (0..3).map(|c| b[c].abs_diff(a[c])).max().unwrap_or(0);
			(PARTLY_COVERED_MIN_LEVELS..UNCOVERED_MIN_LEVELS).contains(&moved)
		})
		.count() as u64
}

/// The pixels that change when the lamp glows are left out, and how many of them lie under a sprite of a higher level.
fn lamp_glow_pixels(
	renderer: &TileRenderer,
	frame: &Frame,
	player_level: i32,
) -> Result<(u64, u64), String> {
	let with = renderer.render_world_pass(frame).map_err(|e| e.to_string())?;
	let mut without_glow = frame.clone();
	without_glow.draws.retain(|d| !d.lamp_glow);
	let without = renderer.render_world_pass(&without_glow).map_err(|e| e.to_string())?;
	let upper = upper_level_coverage(frame, player_level);
	let (mut shown, mut covered) = (0, 0);
	for (index, (a, b)) in
		with.rgba.as_chunks::<4>().0.iter().zip(without.rgba.as_chunks::<4>().0).enumerate()
	{
		if (0..3).any(|c| a[c].abs_diff(b[c]) > CHANGED_LEVELS) {
			shown += 1;
			covered += u64::from(upper[index]);
		}
	}
	Ok((shown, covered))
}

/// Which pixels of the world picture a sprite of a level above the player's covers with a visible texel.
fn upper_level_coverage(
	frame: &Frame,
	player_level: i32,
) -> Vec<bool> {
	let (width, height) = (frame.width as i64, frame.height as i64);
	let mut covered = vec![false; (width * height) as usize];
	for (index, draw) in frame.draws.iter().enumerate().filter(|(_, d)| d.level > player_level) {
		let atlas = frame.atlas_of_draw(index);
		let rect = draw.quad.rect;
		let (left, top) = (rect.left.round() as i64, rect.top.round() as i64);
		for row in 0..draw.quad.atlas.height as i64 {
			for column in 0..draw.quad.atlas.width as i64 {
				let (x, y) = (left + column, top + row);
				if x < 0 || y < 0 || x >= width || y >= height {
					continue;
				}
				let texel = ((i64::from(draw.quad.atlas.y) + row) * i64::from(atlas.width)
					+ i64::from(draw.quad.atlas.x)
					+ column) as usize;
				let drawn_depth = atlas.depth[texel * DEPTH_TEXEL_BYTES + 1] > 0;
				let visible = atlas.rgba[texel * 4 + 3] > 0 && (draw.quad.flat || drawn_depth);
				if visible {
					covered[(y * width + x) as usize] = true;
				}
			}
		}
	}
	covered
}

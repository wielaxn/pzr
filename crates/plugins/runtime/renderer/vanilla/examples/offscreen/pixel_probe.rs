//! `--probe X,Y`: lists the sprites of a frame that cover one pixel of the world picture, in drawing order, with
//! what the depth rule of spec draw-order.md O2a works from. For finding out which sprite pair makes a stray pixel.

use pz_render_shared::frame::{DEPTH_TEXEL_BYTES, Frame, TileDraw};

const PICTURE_LEVELS: i32 = 255;
const LEVELS_PER_KEY: f32 = 64.0;
/// Pairs closer than this many depth levels count as a near tie.
const NEAR_TIE_LEVELS: f32 = 2.0;

/// Prints the covering sprites of every probe pixel to stderr.
pub fn report(
	shot_name: &str,
	frame: &Frame,
	probes: &[(u32, u32)],
) {
	for &(x, y) in probes {
		eprintln!("probe {shot_name} pixel ({x}, {y}):");
		for (index, draw) in frame.draws.iter().enumerate() {
			if let Some(line) = describe(frame, index, draw, x, y) {
				eprintln!("{line}");
			}
		}
	}
}

fn describe(
	frame: &Frame,
	index: usize,
	draw: &TileDraw,
	x: u32,
	y: u32,
) -> Option<String> {
	let rect = &draw.quad.rect;
	let column = (f64::from(x) - rect.left).floor();
	let row = (f64::from(y) - rect.top).floor();
	if column < 0.0 || row < 0.0 || column >= rect.width || row >= rect.height {
		return None;
	}
	let (atlas, pixels) = (draw.quad.atlas, frame.atlas_of_draw(index));
	let texel = ((atlas.y + row as u32) * pixels.width + atlas.x + column as u32) as usize;
	let colour = &pixels.rgba[texel * 4..texel * 4 + 4];
	if colour[3] == 0 {
		return None;
	}
	let grey = i32::from(pixels.depth[texel * DEPTH_TEXEL_BYTES]);
	let level = draw.quad.tile_key * LEVELS_PER_KEY + (PICTURE_LEVELS - grey) as f32;
	Some(format!(
		"  draw {index:5} tile_id {:3} first {} late {} level z {} key {:6.1} flat {} lamp_glow {} rgba {:3},{:3},{:3},{:3} grey {grey:3} depth level {level:8.1}",
		draw.tile_id,
		draw.first_in_tile as u8,
		draw.late_pass as u8,
		draw.level,
		draw.quad.tile_key,
		draw.quad.flat as u8,
		draw.lamp_glow as u8,
		colour[0],
		colour[1],
		colour[2],
		colour[3],
	))
}

/// One sprite pixel competing for a screen pixel.
struct Candidate {
	draw: usize,
	tile_id: u8,
	tile_key: f32,
	level_z: i32,
	flat: bool,
	colour: [u8; 4],
	grey: i32,
	depth_level: f32,
}

fn candidate_at(
	frame: &Frame,
	index: usize,
	draw: &TileDraw,
	x: u32,
	y: u32,
) -> Option<Candidate> {
	let rect = &draw.quad.rect;
	let column = (f64::from(x) - rect.left).floor();
	let row = (f64::from(y) - rect.top).floor();
	if column < 0.0 || row < 0.0 || column >= rect.width || row >= rect.height {
		return None;
	}
	let (atlas, pixels) = (draw.quad.atlas, frame.atlas_of_draw(index));
	let texel = ((atlas.y + row as u32) * pixels.width + atlas.x + column as u32) as usize;
	let colour = [
		pixels.rgba[texel * 4],
		pixels.rgba[texel * 4 + 1],
		pixels.rgba[texel * 4 + 2],
		pixels.rgba[texel * 4 + 3],
	];
	let grey = i32::from(pixels.depth[texel * DEPTH_TEXEL_BYTES]);
	if colour[3] == 0 || (!draw.quad.flat && grey == 0) {
		return None;
	}
	let depth_level = draw.quad.tile_key * LEVELS_PER_KEY + (PICTURE_LEVELS - grey) as f32;
	Some(Candidate {
		draw: index,
		tile_id: draw.tile_id,
		tile_key: draw.quad.tile_key,
		level_z: draw.level,
		flat: draw.quad.flat,
		colour,
		grey,
		depth_level,
	})
}

/// Writes one line per screen pixel where the two nearest sprites of different tiles are within NEAR_TIE_LEVELS of each
/// other in depth (spec draw-order.md O2a ties): pixel, then for the later and the earlier drawn of them tile key, level, alpha, grey, colour.
pub fn write_ties(
	shot_name: &str,
	frame: &Frame,
	path: &std::path::Path,
) {
	let mut lines = String::new();
	for y in 0..frame.height {
		for x in 0..frame.width {
			let mut found: Vec<Candidate> = frame
				.draws
				.iter()
				.enumerate()
				.filter_map(|(i, d)| candidate_at(frame, i, d, x, y))
				.filter(|c| !c.flat)
				.collect();
			if found.len() < 2 {
				continue;
			}
			found.sort_by(|a, b| b.depth_level.total_cmp(&a.depth_level).then(b.draw.cmp(&a.draw)));
			let (first, second) = (&found[0], &found[1]);
			if first.depth_level - second.depth_level > NEAR_TIE_LEVELS
				|| first.tile_id == second.tile_id
			{
				continue;
			}
			let (late, early) = if first.draw > second.draw {
				(first, second)
			} else {
				(second, first)
			};
			lines.push_str(&format!(
				"{shot_name}\t{x}\t{y}\t{}\t{}\n",
				tie_fields(late),
				tie_fields(early)
			));
		}
	}
	let _ = std::fs::write(path, lines);
}

fn tie_fields(c: &Candidate) -> String {
	format!(
		"{}\t{}\t{}\t{}\t{}\t{},{},{}",
		c.draw, c.tile_key, c.level_z, c.colour[3], c.grey, c.colour[0], c.colour[1], c.colour[2]
	) + &format!("\t{}\t{}", c.depth_level, c.tile_id)
}

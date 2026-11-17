//! The built-in font: a bitmap font of our own that needs no file of the install (spec/ui/debug-framework.md FB3, D902). It has the printable ASCII
//! characters, a fixed width for every character and a line height of 16 pixels at the first scale; the second and third scales are the same drawing
//! at twice and three times the size. Each scale is its own font, registered with the picture table as a picture the engine makes.

use std::collections::HashMap;
use std::sync::Arc;

use super::builtin_glyph_art::{ART, ART_COLUMNS, ART_ROWS, FIRST_CODE, LAST_CODE};
use super::interface_textures::{InterfaceTextures, TextureSize};
use crate::types::bitmap_font::BitmapFont;
use crate::types::builtin_font_page::BuiltinFontPage;
use crate::types::glyph::Glyph;
use crate::types::loaded_font::LoadedFont;
use crate::types::resolved_texture::ResolvedTexture;
use crate::types::texture_region::TextureRegion;

/// The scales the built-in font comes in: the line height of a scale is `LINE_HEIGHT_AT_SCALE_1` times it.
pub const BUILTIN_SCALES: [u32; 3] = [1, 2, 3];
/// The names the built-in fonts are known by, one for each of [`BUILTIN_SCALES`]. They are not values of the stock's font enumeration.
pub const BUILTIN_FONT_NAMES: [&str; 3] = ["PzrBuiltin1", "PzrBuiltin2", "PzrBuiltin3"];
/// The line height of the first scale, in pixels.
pub const LINE_HEIGHT_AT_SCALE_1: u32 = 16;

/// How many screen pixels one dot of the art covers at scale 1.
const DOT_PIXELS: u32 = LINE_HEIGHT_AT_SCALE_1 / ART_ROWS;
/// The width of a character's picture and the step to the next one, at scale 1 (every character has the same step).
const GLYPH_WIDTH: u32 = ART_COLUMNS * DOT_PIXELS;
const ADVANCE: u32 = GLYPH_WIDTH + DOT_PIXELS;
/// The columns of the page; the cells have a clear margin so that smoothing never pulls a neighbour's dots in.
const PAGE_COLUMNS: u32 = 16;
const CELL_MARGIN: u32 = 2;

fn character_count() -> u32 {
	LAST_CODE - FIRST_CODE + 1
}

fn page_rows() -> u32 {
	character_count().div_ceil(PAGE_COLUMNS)
}

fn cell_size(scale: u32) -> (u32, u32) {
	(ADVANCE * scale + CELL_MARGIN, LINE_HEIGHT_AT_SCALE_1 * scale + CELL_MARGIN)
}

/// The size of the page picture of a scale.
pub fn page_size(scale: u32) -> (u32, u32) {
	let (cell_width, cell_height) = cell_size(scale);
	(cell_width * PAGE_COLUMNS, cell_height * page_rows())
}

fn cell_origin(
	scale: u32,
	code: u32,
) -> (u32, u32) {
	let index = code - FIRST_CODE;
	let (cell_width, cell_height) = cell_size(scale);
	((index % PAGE_COLUMNS) * cell_width, (index / PAGE_COLUMNS) * cell_height)
}

/// The glyphs and the page of the font at a scale. The space has no picture, only its step.
pub fn builtin_bitmap_font(scale: u32) -> BitmapFont {
	let glyphs: HashMap<u32, Glyph> =
		(FIRST_CODE..=LAST_CODE).map(|code| (code, builtin_glyph(scale, code))).collect();
	BitmapFont {
		glyphs,
		kernings: HashMap::new(),
		pages: vec!["builtin".to_string()],
		base_line: ((ART_ROWS - 1) * DOT_PIXELS * scale) as i32,
	}
}

fn builtin_glyph(
	scale: u32,
	code: u32,
) -> Glyph {
	let (x, y) = cell_origin(scale, code);
	let is_space = code == FIRST_CODE;
	Glyph {
		x: x as i32,
		y: y as i32,
		width: if is_space {
			0
		} else {
			(GLYPH_WIDTH * scale) as i32
		},
		height: if is_space {
			0
		} else {
			(LINE_HEIGHT_AT_SCALE_1 * scale) as i32
		},
		x_offset: 0,
		y_offset: 0,
		x_advance: (ADVANCE * scale) as i32,
		page: 0,
	}
}

/// The pixels of the page at a scale: white where a dot is, clear elsewhere, as red, green, blue, alpha bytes with the top row first.
pub fn page_pixels(scale: u32) -> Vec<u8> {
	let (width, height) = page_size(scale);
	let mut pixels = vec![0u8; (width * height * 4) as usize];
	for code in FIRST_CODE..=LAST_CODE {
		let (origin_x, origin_y) = cell_origin(scale, code);
		let art = &ART[(code - FIRST_CODE) as usize];
		for (row, bits) in art.iter().enumerate() {
			for column in 0..ART_COLUMNS {
				if bits & (1 << (ART_COLUMNS - 1 - column)) != 0 {
					fill_dot(&mut pixels, width, (origin_x, origin_y), (column, row as u32), scale);
				}
			}
		}
	}
	pixels
}

fn fill_dot(
	pixels: &mut [u8],
	page_width: u32,
	origin: (u32, u32),
	dot: (u32, u32),
	scale: u32,
) {
	let side = DOT_PIXELS * scale;
	for y in 0..side {
		for x in 0..side {
			let (px, py) = (origin.0 + dot.0 * side + x, origin.1 + dot.1 * side + y);
			let at = ((py * page_width + px) * 4) as usize;
			pixels[at..at + 4].copy_from_slice(&[255, 255, 255, 255]);
		}
	}
}

/// The built-in fonts of every scale, with their pictures registered with `textures`, in the order of [`BUILTIN_SCALES`].
pub fn register_builtin_fonts(textures: &InterfaceTextures) -> Vec<Arc<LoadedFont>> {
	BUILTIN_SCALES.iter().map(|scale| register_one(textures, *scale)).collect()
}

fn register_one(
	textures: &InterfaceTextures,
	scale: u32,
) -> Arc<LoadedFont> {
	let (width, height) = page_size(scale);
	let picture = textures.register_live_picture(Arc::new(BuiltinFontPage::new(scale)));
	let page = ResolvedTexture {
		key: format!("pzr:builtin-font-{scale}"),
		size: TextureSize::whole(width as i32, height as i32),
		region: TextureRegion {
			picture,
			x: 0,
			y: 0,
			width: width as i32,
			height: height as i32,
		},
	};
	Arc::new(LoadedFont {
		font: builtin_bitmap_font(scale),
		pages: vec![Some(page)],
		fallback: None,
	})
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn the_line_height_is_sixteen_at_the_first_scale_and_a_multiple_after() {
		let heights: Vec<i32> =
			BUILTIN_SCALES.iter().map(|scale| builtin_bitmap_font(*scale).line_height()).collect();
		assert_eq!(heights, [16, 32, 48]);
	}

	#[test]
	fn every_printable_character_has_a_glyph_of_one_width() {
		let font = builtin_bitmap_font(1);
		assert_eq!(font.glyphs.len(), 95);
		assert!(font.glyphs.values().all(|glyph| glyph.x_advance == 12));
	}

	#[test]
	fn the_page_holds_dots_inside_its_glyph_rectangles_only() {
		let (width, height) = page_size(1);
		assert_eq!(page_pixels(1).len(), (width * height * 4) as usize);
		let font = builtin_bitmap_font(1);
		let letter = font.glyph(u32::from(b'I')).expect("a glyph for I");
		let pixels = page_pixels(1);
		let alpha_at = |x: i32, y: i32| pixels[((y as u32 * width + x as u32) * 4 + 3) as usize];
		// The top row of an I is dots in the middle three columns (6 to 14 of 10 pixels): the corner is clear.
		assert_eq!(alpha_at(letter.x, letter.y), 0);
		assert_eq!(alpha_at(letter.x + 4, letter.y), 255);
	}
}

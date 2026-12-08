//! Depth pictures (`media/depthmaps/DEPTH_<tileset>.png`): one grey value per pixel, laid out in 128 by 256 cells
//! like the tileset's sprite sheet (spec `spec/render/draw-order.md` D1).
//!
//! The value of a pixel is its grey level as a graphics card would sample it: a palette entry's grey for a
//! palette picture, the grey channel of a grey picture, the red channel of a colour picture. A larger value is
//! nearer to the viewer; 0 marks a pixel that is not drawn. For the palette pictures of the stock install the
//! palette grey falls by about one per palette index, so this reading gives the same ordering as the spec's
//! "pixel value" on the shared wall pictures (see the open question in `spec/QUESTIONS.md`, R-depthmodes).
//!
//! A palette picture marks its see-through entry with a transparent colour, so a pixel of a palette picture is
//! not drawn only where its entry is transparent: an opaque entry of grey 0 is drawn, at level 0. The other
//! pictures have no such mark and keep 0 as "not drawn".

use crate::logic::image::ImageError;

/// Width of one depth cell in pixels (the default sprite frame).
pub const DEPTH_CELL_WIDTH: u32 = 128;
/// Height of one depth cell in pixels.
pub const DEPTH_CELL_HEIGHT: u32 = 256;

/// The size of a depth picture: where its 128 by 256 cells lie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DepthSize {
	pub width: u32,
	pub height: u32,
}

impl DepthSize {
	/// How many cells fit across the picture.
	pub fn cells_across(&self) -> u32 {
		(self.width / DEPTH_CELL_WIDTH).max(1)
	}

	/// The top-left pixel of cell number `index` (column `index mod across`, row `index div across`), `None`
	/// when the cell lies outside the picture.
	pub fn cell_origin(
		&self,
		index: u32,
	) -> Option<(u32, u32)> {
		let across = self.cells_across();
		let origin = ((index % across) * DEPTH_CELL_WIDTH, (index / across) * DEPTH_CELL_HEIGHT);
		let inside = origin.0 + DEPTH_CELL_WIDTH <= self.width
			&& origin.1 + DEPTH_CELL_HEIGHT <= self.height;
		inside.then_some(origin)
	}
}

/// A rectangle of a depth picture, in pixels from its top-left corner; it may reach past the picture's edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DepthWindow {
	pub x: u32,
	pub y: u32,
	pub width: u32,
	pub height: u32,
}

fn decode_error(error: png::DecodingError) -> ImageError {
	ImageError::Decode(error.to_string())
}

fn depth_decoder(bytes: &[u8]) -> png::Decoder<std::io::Cursor<&[u8]>> {
	let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
	decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
	decoder
}

/// The size of a depth picture, from its header alone.
pub fn depth_picture_size(bytes: &[u8]) -> Result<DepthSize, ImageError> {
	let reader = depth_decoder(bytes).read_info().map_err(decode_error)?;
	let info = reader.info();
	Ok(DepthSize {
		width: info.width,
		height: info.height,
	})
}

/// How many bytes one pixel takes in a decoded row of this colour type.
fn bytes_per_pixel(color: png::ColorType) -> Result<usize, ImageError> {
	match color {
		png::ColorType::Grayscale => Ok(1),
		png::ColorType::GrayscaleAlpha => Ok(2),
		png::ColorType::Rgb => Ok(3),
		png::ColorType::Rgba => Ok(4),
		png::ColorType::Indexed => Err(ImageError::Decode("palette was not expanded".to_owned())),
	}
}

/// A decoded colour picture with a transparent palette entry has four bytes a pixel, the alpha last.
const RGBA_BYTES: usize = 4;
const ALPHA_OFFSET: usize = 3;

/// What a window of a depth picture holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DepthPixels {
	/// One grey level per pixel, rows from the top; 0 for a pixel that is not drawn and for one drawn at level 0.
	pub levels: Vec<u8>,
	/// The places (row times the window's width plus column, ascending) of the pixels drawn at level 0.
	pub drawn_at_zero: Vec<u32>,
}

/// One decoded row of the picture and how to read its pixels.
struct PictureRow<'a> {
	data: &'a [u8],
	width: usize,
	/// Bytes of one pixel in `data`.
	step: usize,
	is_palette: bool,
}

impl PictureRow<'_> {
	fn level_at(
		&self,
		column: usize,
	) -> u8 {
		self.data[column * self.step]
	}

	/// Whether a pixel of level 0 is drawn: only in a palette picture, and there unless its entry is transparent.
	fn is_drawn_at_zero(
		&self,
		column: usize,
	) -> bool {
		let transparent =
			self.step == RGBA_BYTES && self.data[column * self.step + ALPHA_OFFSET] == 0;
		self.is_palette && !transparent
	}
}

/// Decodes a depth picture row by row and returns, for each window, its pixels (rows from the top); a pixel outside the
/// picture reads 0 and is not drawn. Only the rows down to the last window are decoded and no row is kept, so the picture is never held whole.
pub fn decode_depth_windows(
	bytes: &[u8],
	windows: &[DepthWindow],
) -> Result<Vec<DepthPixels>, ImageError> {
	let mut reader = depth_decoder(bytes).read_info().map_err(decode_error)?;
	let step = bytes_per_pixel(reader.output_color_type().0)?;
	let is_palette = reader.info().color_type == png::ColorType::Indexed;
	let picture_width = reader.info().width as usize;
	let mut pixels: Vec<DepthPixels> = windows
		.iter()
		.map(|w| DepthPixels {
			levels: vec![0; w.width as usize * w.height as usize],
			drawn_at_zero: Vec::new(),
		})
		.collect();
	let last_row = windows.iter().map(|w| u64::from(w.y) + u64::from(w.height)).max().unwrap_or(0);
	let mut y = 0u64;
	while y < last_row {
		let Some(data) = reader.next_row().map_err(decode_error)? else {
			break;
		};
		let row = PictureRow {
			data: data.data(),
			width: picture_width,
			step,
			is_palette,
		};
		for (window, out) in windows.iter().zip(pixels.iter_mut()) {
			copy_row_of_window(&row, y, window, out);
		}
		y += 1;
	}
	Ok(pixels)
}

/// Copies the part of picture row `y` that window covers into the window's pixels.
fn copy_row_of_window(
	row: &PictureRow<'_>,
	y: u64,
	window: &DepthWindow,
	out: &mut DepthPixels,
) {
	let top = u64::from(window.y);
	if y < top || y >= top + u64::from(window.height) {
		return;
	}
	let width = window.width as usize;
	let target = (y - top) as usize * width;
	let first = window.x as usize;
	let inside = row.width.saturating_sub(first).min(width);
	for column in 0..inside {
		let level = row.level_at(first + column);
		out.levels[target + column] = level;
		if level == 0 && row.is_drawn_at_zero(first + column) {
			out.drawn_at_zero.push((target + column) as u32);
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn encode(
		width: u32,
		height: u32,
		color: png::ColorType,
		data: &[u8],
		palette: Option<&[u8]>,
	) -> Vec<u8> {
		let mut out = Vec::new();
		{
			let mut encoder = png::Encoder::new(&mut out, width, height);
			encoder.set_color(color);
			encoder.set_depth(png::BitDepth::Eight);
			if let Some(entries) = palette {
				encoder.set_palette(entries.to_vec());
			}
			let mut writer = encoder.write_header().unwrap();
			writer.write_image_data(data).unwrap();
		}
		out
	}

	fn whole_pixels(bytes: &[u8]) -> DepthPixels {
		let size = depth_picture_size(bytes).unwrap();
		let window = DepthWindow {
			x: 0,
			y: 0,
			width: size.width,
			height: size.height,
		};
		decode_depth_windows(bytes, &[window]).unwrap().remove(0)
	}

	fn whole(bytes: &[u8]) -> Vec<u8> {
		whole_pixels(bytes).levels
	}

	/// A palette picture whose entry 0 is transparent, entry 1 is a far grey and entry 2 is opaque black.
	fn picture_with_transparent_entry(data: &[u8]) -> Vec<u8> {
		let palette = [0, 0, 0, 250, 250, 250, 0, 0, 0];
		let mut out = Vec::new();
		{
			let mut encoder = png::Encoder::new(&mut out, data.len() as u32, 1);
			encoder.set_color(png::ColorType::Indexed);
			encoder.set_depth(png::BitDepth::Eight);
			encoder.set_palette(palette.to_vec());
			encoder.set_trns(vec![0]);
			let mut writer = encoder.write_header().unwrap();
			writer.write_image_data(data).unwrap();
		}
		out
	}

	#[test]
	fn a_palette_picture_gives_the_grey_of_each_entry() {
		let palette = [0, 0, 0, 250, 250, 250, 100, 100, 100];
		let bytes = encode(3, 1, png::ColorType::Indexed, &[0, 1, 2], Some(&palette));
		assert_eq!(whole(&bytes), vec![0, 250, 100]);
	}

	// ledger: render.order.depth.002
	#[test]
	fn an_opaque_black_palette_entry_is_drawn_at_level_zero_and_a_transparent_one_is_not() {
		let bytes = picture_with_transparent_entry(&[0, 1, 2, 0, 2]);
		let pixels = whole_pixels(&bytes);
		assert_eq!(pixels.levels, vec![0, 250, 0, 0, 0]);
		assert_eq!(pixels.drawn_at_zero, vec![2, 4]);
	}

	#[test]
	fn a_palette_picture_without_a_transparent_entry_draws_every_pixel() {
		let palette = [0, 0, 0, 250, 250, 250];
		let bytes = encode(2, 1, png::ColorType::Indexed, &[0, 1], Some(&palette));
		let pixels = whole_pixels(&bytes);
		assert_eq!(pixels.levels, vec![0, 250]);
		assert_eq!(pixels.drawn_at_zero, vec![0]);
	}

	#[test]
	fn a_picture_that_is_not_a_palette_picture_never_draws_level_zero() {
		let bytes = encode(2, 1, png::ColorType::GrayscaleAlpha, &[0, 255, 0, 0], None);
		assert!(whole_pixels(&bytes).drawn_at_zero.is_empty());
		let grey = encode(2, 1, png::ColorType::Grayscale, &[0, 9], None);
		assert!(whole_pixels(&grey).drawn_at_zero.is_empty());
	}

	#[test]
	fn the_drawn_places_of_a_window_count_from_the_windows_own_corner() {
		let bytes = picture_with_transparent_entry(&[0, 2, 1, 2, 2, 0]);
		let window = DepthWindow {
			x: 2,
			y: 0,
			width: 3,
			height: 1,
		};
		let pixels = decode_depth_windows(&bytes, &[window]).unwrap().remove(0);
		assert_eq!(pixels.levels, vec![250, 0, 0]);
		assert_eq!(pixels.drawn_at_zero, vec![1, 2]);
	}

	#[test]
	fn a_grey_alpha_picture_gives_the_grey_channel() {
		let bytes = encode(2, 1, png::ColorType::GrayscaleAlpha, &[200, 255, 0, 0], None);
		assert_eq!(whole(&bytes), vec![200, 0]);
	}

	#[test]
	fn a_window_reads_its_rectangle_and_zero_beyond_the_picture() {
		let data: Vec<u8> = (1..=12).collect();
		let bytes = encode(4, 3, png::ColorType::Grayscale, &data, None);
		let inside = DepthWindow {
			x: 1,
			y: 1,
			width: 2,
			height: 2,
		};
		let reaching_out = DepthWindow {
			x: 3,
			y: 2,
			width: 3,
			height: 2,
		};
		let pixels = decode_depth_windows(&bytes, &[inside, reaching_out]).unwrap();
		assert_eq!(pixels[0].levels, vec![6, 7, 10, 11]);
		assert_eq!(pixels[1].levels, vec![12, 0, 0, 0, 0, 0]);
	}

	#[test]
	fn cells_are_laid_out_row_by_row_across_the_picture() {
		let map = DepthSize {
			width: 256,
			height: 512,
		};
		assert_eq!(map.cell_origin(0), Some((0, 0)));
		assert_eq!(map.cell_origin(1), Some((128, 0)));
		assert_eq!(map.cell_origin(3), Some((128, 256)));
		assert_eq!(map.cell_origin(4), None);
	}
}

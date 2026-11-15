//! Decoding a page image to 8-bit straight-alpha RGBA and cutting sub-textures out of it (spec texture-packs.md D1
//! to D3).

use std::fmt;

use crate::logic::texture_pack::SubTexture;

const RGBA_BYTES: usize = 4;
const OPAQUE: u8 = 255;

/// A decoded image: rows from the top, each pixel R, G, B, A.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RgbaImage {
	pub width: u32,
	pub height: u32,
	pub pixels: Vec<u8>,
}

/// Why an image could not be decoded or cut.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageError {
	Decode(String),
	/// The rectangle is not inside the image.
	OutsideImage,
}

impl fmt::Display for ImageError {
	fn fmt(
		&self,
		f: &mut fmt::Formatter<'_>,
	) -> fmt::Result {
		match self {
			ImageError::Decode(e) => write!(f, "PNG decoding failed: {e}"),
			ImageError::OutsideImage => write!(f, "sub-texture rectangle is outside its page"),
		}
	}
}

impl std::error::Error for ImageError {}

/// D1, D2: decodes a PNG file to 8-bit RGBA: palettes expanded with their `tRNS` alpha, grey copied to the three
/// colour channels, 16-bit samples reduced to their high byte, colours of transparent pixels kept.
pub fn decode_png(bytes: &[u8]) -> Result<RgbaImage, ImageError> {
	let mut decoder = png_decoder(bytes);
	decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
	let mut reader = decoder.read_info().map_err(decode_error)?;
	let buffer_size =
		reader.output_buffer_size().ok_or(ImageError::Decode("image too large".to_owned()))?;
	let mut buffer = vec![0; buffer_size];
	let frame = reader.next_frame(&mut buffer).map_err(decode_error)?;
	buffer.truncate(frame.buffer_size());
	let pixels = match frame.color_type {
		// The decoder's own buffer is the image: no second copy of a page.
		png::ColorType::Rgba => buffer,
		color => {
			let mut pixels =
				Vec::with_capacity(buffer.len() / samples_per_pixel(color)? * RGBA_BYTES);
			append_rgba(color, &buffer, &mut pixels)?;
			pixels
		}
	};
	Ok(RgbaImage {
		width: frame.width,
		height: frame.height,
		pixels,
	})
}

fn png_decoder(bytes: &[u8]) -> png::Decoder<std::io::Cursor<&[u8]>> {
	png::Decoder::new(std::io::Cursor::new(bytes))
}

fn decode_error(error: png::DecodingError) -> ImageError {
	ImageError::Decode(error.to_string())
}

fn not_expanded() -> ImageError {
	ImageError::Decode("palette was not expanded".to_owned())
}

fn samples_per_pixel(color: png::ColorType) -> Result<usize, ImageError> {
	match color {
		png::ColorType::Grayscale => Ok(1),
		png::ColorType::GrayscaleAlpha => Ok(2),
		png::ColorType::Rgb => Ok(3),
		png::ColorType::Rgba => Ok(RGBA_BYTES),
		png::ColorType::Indexed => Err(not_expanded()),
	}
}

/// Appends the pixels of decoded samples of any colour type as straight RGBA.
fn append_rgba(
	color: png::ColorType,
	samples: &[u8],
	out: &mut Vec<u8>,
) -> Result<(), ImageError> {
	match color {
		png::ColorType::Rgba => out.extend_from_slice(samples),
		png::ColorType::Rgb => {
			out.extend(
				samples.as_chunks::<3>().0.iter().flat_map(|[r, g, b]| [*r, *g, *b, OPAQUE]),
			);
		}
		png::ColorType::GrayscaleAlpha => {
			out.extend(samples.as_chunks::<2>().0.iter().flat_map(|[g, a]| [*g, *g, *g, *a]));
		}
		png::ColorType::Grayscale => out.extend(samples.iter().flat_map(|&g| [g, g, g, OPAQUE])),
		png::ColorType::Indexed => return Err(not_expanded()),
	}
	Ok(())
}

/// A rectangle of a page image, in pixels from its top-left corner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Rect {
	x: usize,
	y: usize,
	width: usize,
	height: usize,
}

impl Rect {
	/// The sub-texture's rectangle, `None` when it is not inside a page of this size (D3).
	fn of_sub_texture(
		sub: &SubTexture,
		page: (usize, usize),
	) -> Option<Rect> {
		let as_size = |v: i32| usize::try_from(v).ok();
		let rect = Rect {
			x: as_size(sub.x)?,
			y: as_size(sub.y)?,
			width: as_size(sub.width)?,
			height: as_size(sub.height)?,
		};
		(rect.x + rect.width <= page.0 && rect.y + rect.height <= page.1).then_some(rect)
	}

	fn covers_row(
		&self,
		row: usize,
	) -> bool {
		(self.y..self.y + self.height).contains(&row)
	}
}

/// D1 to D3 for several sub-textures of one page at once: decodes the page row by row and cuts each sub-texture's pixels out as the rows go
/// by, so the page is never held whole and only the sub-textures' own pixels are allocated. The answers are in the order of `subs` and equal
/// `decode_png` followed by `sub_texture_pixels`; a sub-texture that is not inside the page has `None`. The rows below the last
/// sub-texture are not decoded.
pub fn cut_sub_textures(
	bytes: &[u8],
	subs: &[&SubTexture],
) -> Result<Vec<Option<Vec<u8>>>, ImageError> {
	let mut decoder = png_decoder(bytes);
	decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
	let mut reader = decoder.read_info().map_err(decode_error)?;
	let color = reader.output_color_type().0;
	samples_per_pixel(color)?;
	let page = (reader.info().width as usize, reader.info().height as usize);
	let rects: Vec<Option<Rect>> = subs.iter().map(|sub| Rect::of_sub_texture(sub, page)).collect();
	let mut cut: Vec<Option<Vec<u8>>> = rects
		.iter()
		.map(|rect| rect.map(|r| Vec::with_capacity(r.width * r.height * RGBA_BYTES)))
		.collect();
	let last_row = rects.iter().flatten().map(|r| r.y + r.height).max().unwrap_or(0);
	let mut converted: Vec<u8> = Vec::new();
	for row_number in 0..last_row {
		let Some(row) = reader.next_row().map_err(decode_error)? else {
			break;
		};
		let wanted: Vec<usize> = (0..rects.len())
			.filter(|&i| rects[i].is_some_and(|rect| rect.covers_row(row_number)))
			.collect();
		if wanted.is_empty() {
			continue;
		}
		let pixels: &[u8] = if color == png::ColorType::Rgba {
			row.data()
		} else {
			converted.clear();
			append_rgba(color, row.data(), &mut converted)?;
			&converted
		};
		for i in wanted {
			let (rect, out) = (rects[i].expect("wanted rows have a rectangle"), cut[i].as_mut());
			if let Some(out) = out {
				out.extend_from_slice(
					&pixels[rect.x * RGBA_BYTES..(rect.x + rect.width) * RGBA_BYTES],
				);
			}
		}
	}
	Ok(cut)
}

/// D3: the sub-texture's rows, top row first, `width` pixels each.
pub fn sub_texture_pixels(
	page: &RgbaImage,
	sub: &SubTexture,
) -> Result<Vec<u8>, ImageError> {
	let as_size = |v: i32| usize::try_from(v).map_err(|_| ImageError::OutsideImage);
	let (x, y, w, h) =
		(as_size(sub.x)?, as_size(sub.y)?, as_size(sub.width)?, as_size(sub.height)?);
	let (page_w, page_h) = (page.width as usize, page.height as usize);
	if x + w > page_w || y + h > page_h {
		return Err(ImageError::OutsideImage);
	}
	let mut pixels = Vec::with_capacity(w * h * RGBA_BYTES);
	for row in y..y + h {
		let start = (row * page_w + x) * RGBA_BYTES;
		pixels.extend_from_slice(&page.pixels[start..start + w * RGBA_BYTES]);
	}
	Ok(pixels)
}

#[cfg(test)]
mod tests {
	use super::*;

	/// A PNG of the given colour type made with the same library's encoder.
	fn encode(
		width: u32,
		height: u32,
		color: png::ColorType,
		data: &[u8],
		palette: Option<(&[u8], &[u8])>,
	) -> Vec<u8> {
		let mut out = Vec::new();
		{
			let mut encoder = png::Encoder::new(&mut out, width, height);
			encoder.set_color(color);
			encoder.set_depth(png::BitDepth::Eight);
			if let Some((plte, trns)) = palette {
				encoder.set_palette(plte.to_vec());
				encoder.set_trns(trns.to_vec());
			}
			let mut writer = encoder.write_header().unwrap();
			writer.write_image_data(data).unwrap();
		}
		out
	}

	#[test]
	fn grey_alpha_and_palette_pages_become_straight_rgba() {
		let grey =
			decode_png(&encode(2, 1, png::ColorType::GrayscaleAlpha, &[10, 0, 20, 255], None))
				.unwrap();
		assert_eq!(grey.pixels, [10, 10, 10, 0, 20, 20, 20, 255]);
		let palette =
			encode(2, 1, png::ColorType::Indexed, &[0, 1], Some((&[1, 2, 3, 4, 5, 6], &[128])));
		assert_eq!(decode_png(&palette).unwrap().pixels, [1, 2, 3, 128, 4, 5, 6, 255]);
	}

	fn sub(
		x: i32,
		y: i32,
		width: i32,
		height: i32,
	) -> SubTexture {
		SubTexture {
			name: "s".into(),
			x,
			y,
			width,
			height,
			offset_x: 0,
			offset_y: 0,
			frame_width: width,
			frame_height: height,
		}
	}

	#[test]
	fn cutting_while_decoding_equals_decoding_the_page_then_cutting() {
		let rgba: Vec<u8> = (0..6 * 5 * 4).map(|i| (i * 7) as u8).collect();
		let rgb: Vec<u8> = (0..6 * 5 * 3).map(|i| (i * 5) as u8).collect();
		let grey_alpha: Vec<u8> = (0..6 * 5 * 2).map(|i| (i * 3) as u8).collect();
		let grey: Vec<u8> = (0..6 * 5).map(|i| (i * 11) as u8).collect();
		let pages = [
			encode(6, 5, png::ColorType::Rgba, &rgba, None),
			encode(6, 5, png::ColorType::Rgb, &rgb, None),
			encode(6, 5, png::ColorType::GrayscaleAlpha, &grey_alpha, None),
			encode(6, 5, png::ColorType::Grayscale, &grey, None),
			encode(
				6,
				5,
				png::ColorType::Indexed,
				&[0, 1, 2, 0, 1, 2].repeat(5),
				Some((&[1, 2, 3, 4, 5, 6, 7, 8, 9], &[10, 20])),
			),
		];
		let subs = [
			sub(0, 0, 6, 5),
			sub(1, 2, 3, 2),
			sub(5, 4, 1, 1),
			sub(2, 1, 0, 3),
			sub(4, 4, 3, 1),
			sub(-1, 0, 2, 2),
		];
		let refs: Vec<&SubTexture> = subs.iter().collect();
		for bytes in &pages {
			let page = decode_png(bytes).unwrap();
			let expected: Vec<Option<Vec<u8>>> =
				subs.iter().map(|s| sub_texture_pixels(&page, s).ok()).collect();
			assert_eq!(cut_sub_textures(bytes, &refs).unwrap(), expected);
		}
		assert!(cut_sub_textures(b"not a png", &refs).is_err());
	}

	#[test]
	fn sub_textures_are_cut_row_by_row_and_must_fit() {
		let data: Vec<u8> = (0..16 * 4).map(|i| i as u8).collect();
		let page = decode_png(&encode(4, 4, png::ColorType::Rgba, &data, None)).unwrap();
		let sub = SubTexture {
			name: "s".into(),
			x: 1,
			y: 2,
			width: 2,
			height: 1,
			offset_x: 0,
			offset_y: 0,
			frame_width: 2,
			frame_height: 1,
		};
		assert_eq!(sub_texture_pixels(&page, &sub).unwrap(), (36..44).collect::<Vec<u8>>());
		let outside = SubTexture {
			x: 3,
			..sub
		};
		assert_eq!(sub_texture_pixels(&page, &outside), Err(ImageError::OutsideImage));
		assert!(decode_png(b"not a png").is_err());
	}
}

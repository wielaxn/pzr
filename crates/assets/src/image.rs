//! Decoding a page image to 8-bit straight-alpha RGBA and cutting sub-textures out of it (spec texture-packs.md D1
//! to D3).

use std::fmt;

use crate::texture_pack::SubTexture;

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
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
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
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder
        .read_info()
        .map_err(|e| ImageError::Decode(e.to_string()))?;
    let buffer_size = reader
        .output_buffer_size()
        .ok_or(ImageError::Decode("image too large".to_owned()))?;
    let mut buffer = vec![0; buffer_size];
    let frame = reader
        .next_frame(&mut buffer)
        .map_err(|e| ImageError::Decode(e.to_string()))?;
    let samples = &buffer[..frame.buffer_size()];
    let pixels = match frame.color_type {
        png::ColorType::Rgba => samples.to_vec(),
        png::ColorType::Rgb => samples
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|[r, g, b]| [*r, *g, *b, OPAQUE])
            .collect(),
        png::ColorType::GrayscaleAlpha => samples
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|[g, a]| [*g, *g, *g, *a])
            .collect(),
        png::ColorType::Grayscale => samples.iter().flat_map(|&g| [g, g, g, OPAQUE]).collect(),
        png::ColorType::Indexed => {
            return Err(ImageError::Decode("palette was not expanded".to_owned()));
        }
    };
    Ok(RgbaImage {
        width: frame.width,
        height: frame.height,
        pixels,
    })
}

/// D3: the sub-texture's rows, top row first, `width` pixels each.
pub fn sub_texture_pixels(page: &RgbaImage, sub: &SubTexture) -> Result<Vec<u8>, ImageError> {
    let as_size = |v: i32| usize::try_from(v).map_err(|_| ImageError::OutsideImage);
    let (x, y, w, h) = (
        as_size(sub.x)?,
        as_size(sub.y)?,
        as_size(sub.width)?,
        as_size(sub.height)?,
    );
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
        let grey = decode_png(&encode(
            2,
            1,
            png::ColorType::GrayscaleAlpha,
            &[10, 0, 20, 255],
            None,
        ))
        .unwrap();
        assert_eq!(grey.pixels, [10, 10, 10, 0, 20, 20, 20, 255]);
        let palette = encode(
            2,
            1,
            png::ColorType::Indexed,
            &[0, 1],
            Some((&[1, 2, 3, 4, 5, 6], &[128])),
        );
        assert_eq!(
            decode_png(&palette).unwrap().pixels,
            [1, 2, 3, 128, 4, 5, 6, 255]
        );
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
        assert_eq!(
            sub_texture_pixels(&page, &sub).unwrap(),
            (36..44).collect::<Vec<u8>>()
        );
        let outside = SubTexture { x: 3, ..sub };
        assert_eq!(
            sub_texture_pixels(&page, &outside),
            Err(ImageError::OutsideImage)
        );
        assert!(decode_png(b"not a png").is_err());
    }
}

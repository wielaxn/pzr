//! Depth pictures (`media/depthmaps/DEPTH_<tileset>.png`): one grey value per pixel, laid out in 128 by 256 cells
//! like the tileset's sprite sheet (spec `spec/render/draw-order.md` D1).
//!
//! The value of a pixel is its grey level as a graphics card would sample it: a palette entry's grey for a
//! palette picture, the grey channel of a grey picture, the red channel of a colour picture. A larger value is
//! nearer to the viewer; 0 marks a pixel that is not drawn. For the palette pictures of the stock install the
//! palette grey falls by about one per palette index, so this reading gives the same ordering as the spec's
//! "pixel value" on the shared wall pictures (see the open question in `spec/QUESTIONS.md`, R-depthmodes).

use crate::image::ImageError;

/// Width of one depth cell in pixels (the default sprite frame).
pub const DEPTH_CELL_WIDTH: u32 = 128;
/// Height of one depth cell in pixels.
pub const DEPTH_CELL_HEIGHT: u32 = 256;

/// A decoded depth picture: rows from the top, one grey level per pixel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DepthMap {
    pub width: u32,
    pub height: u32,
    pub levels: Vec<u8>,
}

impl DepthMap {
    /// How many cells fit across the picture.
    pub fn cells_across(&self) -> u32 {
        (self.width / DEPTH_CELL_WIDTH).max(1)
    }

    /// The level at a pixel, `None` outside the picture.
    pub fn level_at(&self, x: u32, y: u32) -> Option<u8> {
        if x >= self.width || y >= self.height {
            return None;
        }
        self.levels
            .get(y as usize * self.width as usize + x as usize)
            .copied()
    }

    /// The top-left pixel of cell number `index` (column `index mod across`, row `index div across`), `None`
    /// when the cell lies outside the picture.
    pub fn cell_origin(&self, index: u32) -> Option<(u32, u32)> {
        let across = self.cells_across();
        let origin = (
            (index % across) * DEPTH_CELL_WIDTH,
            (index / across) * DEPTH_CELL_HEIGHT,
        );
        let inside = origin.0 + DEPTH_CELL_WIDTH <= self.width
            && origin.1 + DEPTH_CELL_HEIGHT <= self.height;
        inside.then_some(origin)
    }
}

/// Decodes a depth picture to one grey level per pixel.
pub fn decode_depth_map(bytes: &[u8]) -> Result<DepthMap, ImageError> {
    let fail = |e: png::DecodingError| ImageError::Decode(e.to_string());
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(fail)?;
    let size = reader
        .output_buffer_size()
        .ok_or(ImageError::Decode("image too large".to_owned()))?;
    let mut buffer = vec![0; size];
    let frame = reader.next_frame(&mut buffer).map_err(fail)?;
    let samples = &buffer[..frame.buffer_size()];
    let step = match frame.color_type {
        png::ColorType::Grayscale => 1,
        png::ColorType::GrayscaleAlpha => 2,
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        png::ColorType::Indexed => {
            return Err(ImageError::Decode("palette was not expanded".to_owned()));
        }
    };
    let levels = samples.chunks_exact(step).map(|pixel| pixel[0]).collect();
    Ok(DepthMap {
        width: frame.width,
        height: frame.height,
        levels,
    })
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

    #[test]
    fn a_palette_picture_gives_the_grey_of_each_entry() {
        let palette = [0, 0, 0, 250, 250, 250, 100, 100, 100];
        let bytes = encode(3, 1, png::ColorType::Indexed, &[0, 1, 2], Some(&palette));
        let map = decode_depth_map(&bytes).unwrap();
        assert_eq!(map.levels, vec![0, 250, 100]);
    }

    #[test]
    fn a_grey_alpha_picture_gives_the_grey_channel() {
        let bytes = encode(
            2,
            1,
            png::ColorType::GrayscaleAlpha,
            &[200, 255, 0, 0],
            None,
        );
        assert_eq!(decode_depth_map(&bytes).unwrap().levels, vec![200, 0]);
    }

    #[test]
    fn cells_are_laid_out_row_by_row_across_the_picture() {
        let map = DepthMap {
            width: 256,
            height: 512,
            levels: vec![0; 256 * 512],
        };
        assert_eq!(map.cell_origin(0), Some((0, 0)));
        assert_eq!(map.cell_origin(1), Some((128, 0)));
        assert_eq!(map.cell_origin(3), Some((128, 256)));
        assert_eq!(map.cell_origin(4), None);
    }
}

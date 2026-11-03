//! Writing a rendered picture: the PNG file, its hash, and the numbers the sidecar's checks need.

use std::path::Path;

use sha2::{Digest, Sha256};

const RGBA_BYTES: usize = 4;
const RGB_BYTES: usize = 3;
/// Rec. 601 weights of the grey level.
const LUMA_WEIGHTS: [f64; 3] = [0.299, 0.587, 0.114];

/// A finished picture: rows from the top, each pixel R, G, B, A.
#[derive(Debug, Clone)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Picture {
    fn pixels(&self) -> &[[u8; RGBA_BYTES]] {
        self.rgba.as_chunks::<RGBA_BYTES>().0
    }

    /// The PNG file bytes (8-bit RGB: the picture is opaque).
    pub fn to_png(&self) -> Result<Vec<u8>, String> {
        let rgb: Vec<u8> = self
            .pixels()
            .iter()
            .flat_map(|p| [p[0], p[1], p[2]])
            .collect();
        debug_assert_eq!(
            rgb.len(),
            self.width as usize * self.height as usize * RGB_BYTES
        );
        let mut bytes = Vec::new();
        let mut encoder = png::Encoder::new(&mut bytes, self.width, self.height);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
        writer.write_image_data(&rgb).map_err(|e| e.to_string())?;
        writer.finish().map_err(|e| e.to_string())?;
        Ok(bytes)
    }

    /// Standard deviation of the grey levels (0 to 255).
    pub fn grey_stddev(&self) -> f64 {
        let pixels = self.pixels();
        let count = pixels.len().max(1) as f64;
        let grey = |p: &[u8; RGBA_BYTES]| {
            LUMA_WEIGHTS
                .iter()
                .zip(p)
                .map(|(w, &c)| w * f64::from(c))
                .sum::<f64>()
        };
        let mean = pixels.iter().map(grey).sum::<f64>() / count;
        let variance = pixels.iter().map(|p| (grey(p) - mean).powi(2)).sum::<f64>() / count;
        variance.sqrt()
    }
}

/// Writes PNG bytes to a file and returns their SHA-256 as lower-case hex.
pub fn write_png_file(path: &Path, png_bytes: &[u8]) -> Result<String, String> {
    std::fs::write(path, png_bytes).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    Ok(sha256_hex(png_bytes))
}

/// SHA-256 as lower-case hex.
pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flat_picture_has_no_spread_and_a_two_tone_picture_has() {
        let flat = Picture {
            width: 2,
            height: 1,
            rgba: vec![10, 10, 10, 255, 10, 10, 10, 255],
        };
        assert_eq!(flat.grey_stddev(), 0.0);
        let two_tone = Picture {
            width: 2,
            height: 1,
            rgba: vec![0, 0, 0, 255, 255, 255, 255, 255],
        };
        assert!((two_tone.grey_stddev() - 127.5).abs() < 0.01);
    }

    #[test]
    fn the_png_decodes_back_to_the_same_pixels() {
        let picture = Picture {
            width: 2,
            height: 1,
            rgba: vec![1, 2, 3, 255, 4, 5, 6, 255],
        };
        let bytes = picture.to_png().unwrap();
        let decoded = pz_assets::decode_png(&bytes).unwrap();
        assert_eq!(decoded.pixels, picture.rgba);
    }

    #[test]
    fn sha256_of_abc_is_the_known_digest() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }
}

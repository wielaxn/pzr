//! The see-through picture of the tree fade (spec tree-fade.md TF5, TF6): the stock's own `media/mask_transparency_player.png`, read from the
//! user's install as data and never kept in the repository. Only its alpha channel is used: a window pixel is inside the zone when the
//! bilinear share of set texels at its middle is above the alpha test.

use std::path::Path;
use std::sync::Arc;

/// The side of the picture in texels.
pub const MASK_SIDE: usize = 1024;
/// TF5: a pixel is in the zone when the weighted share of set texels at its middle is above this.
pub const ALPHA_TEST: f32 = 0.1;
/// TF5: the picture is drawn at twice its size, so one texel covers this many units.
pub const UNITS_PER_TEXEL: f32 = 2.0;
/// The install file of the picture, relative to the install.
const MASK_FILE: &str = "media/mask_transparency_player.png";

/// The alpha channel of the see-through picture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeMask {
	/// `MASK_SIDE` by `MASK_SIDE` alpha values, row by row.
	pub alpha: Vec<u8>,
}

impl TreeMask {
	/// Reads the picture of an install; `None` when the file is missing or is not a 1,024 by 1,024 RGBA picture (the trees then fade
	/// nowhere on the screen).
	pub fn open(install: &Path) -> Option<Arc<TreeMask>> {
		let file = std::fs::File::open(install.join(MASK_FILE)).ok()?;
		let mut reader = png::Decoder::new(std::io::BufReader::new(file)).read_info().ok()?;
		let mut bytes = vec![0; reader.output_buffer_size()?];
		let info = reader.next_frame(&mut bytes).ok()?;
		let side = MASK_SIDE as u32;
		if info.width != side || info.height != side || info.color_type != png::ColorType::Rgba {
			return None;
		}
		let alpha = bytes.as_chunks::<4>().0.iter().map(|texel| texel[3]).collect();
		Some(Arc::new(TreeMask {
			alpha,
		}))
	}

	/// The picture of the texels, as 0 or 1 floats.
	fn texel(
		&self,
		x: i64,
		y: i64,
	) -> f32 {
		let side = MASK_SIDE as i64;
		if x < 0 || y < 0 || x >= side || y >= side {
			return 0.0;
		}
		f32::from(self.alpha[(y * side + x) as usize]) / 255.0
	}

	/// The bilinear read of the picture at a place in texels (the middle of a texel is at half a texel).
	pub fn bilinear(
		&self,
		x: f32,
		y: f32,
	) -> f32 {
		let (u, v) = (x - 0.5, y - 0.5);
		let (x0, y0) = (u.floor(), v.floor());
		let (fx, fy) = (u - x0, v - y0);
		let (x0, y0) = (x0 as i64, y0 as i64);
		let top = self.texel(x0, y0) * (1.0 - fx) + self.texel(x0 + 1, y0) * fx;
		let bottom = self.texel(x0, y0 + 1) * (1.0 - fx) + self.texel(x0 + 1, y0 + 1) * fx;
		top * (1.0 - fy) + bottom * fy
	}

	/// TF5, TF6: whether a pixel of the world picture is inside the zone. `from_middle` is its middle in units from the window's middle.
	pub fn is_inside(
		&self,
		from_middle: (f32, f32),
	) -> bool {
		let half = (MASK_SIDE / 2) as f32;
		let x = from_middle.0 / UNITS_PER_TEXEL + half;
		let y = from_middle.1 / UNITS_PER_TEXEL + half;
		self.bilinear(x, y) > ALPHA_TEST
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn mask_with(set: &[(usize, usize)]) -> TreeMask {
		let mut alpha = vec![0; MASK_SIDE * MASK_SIDE];
		for &(x, y) in set {
			alpha[y * MASK_SIDE + x] = 255;
		}
		TreeMask {
			alpha,
		}
	}

	#[test]
	fn a_pixel_over_a_set_texel_is_inside_and_one_far_from_it_is_not() {
		let mask = mask_with(&[(512, 512)]);
		assert!(mask.is_inside((1.0, 1.0)));
		assert!(!mask.is_inside((40.0, 40.0)));
	}

	#[test]
	fn a_side_neighbour_is_enough_and_a_corner_neighbour_alone_is_not() {
		// the middle of a pixel one unit past the texel's edge reads a side neighbour at about 0.19 and a corner at about 0.06
		let mask = mask_with(&[(513, 512)]);
		assert!(mask.is_inside((1.38, 1.0)));
		let corner = mask_with(&[(513, 513)]);
		assert!(!corner.is_inside((1.38, 1.38)));
	}

	#[test]
	fn the_zone_is_in_units_so_a_zoomed_window_reads_further_out() {
		let mask = mask_with(&[(612, 512)]);
		assert!(mask.is_inside((201.0, 1.0)));
		assert!(!mask.is_inside((101.0, 1.0)));
	}
}

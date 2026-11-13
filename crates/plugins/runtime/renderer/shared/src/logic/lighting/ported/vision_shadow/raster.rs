//! The polygon's triangles drawn into a mask at half the window's resolution, one byte a texel: 255 inside the shadow, 0 outside. The shader darkens the
//! floor pixels by it (`vision-darkening.md` VD7). Track P: a pixel of the window reads the texel under it, and the edge of the shadow is hard.

use std::sync::Arc;

use super::geometry::Triangle;
use crate::projection::Camera;

/// Window pixels to a mask texel: the mask has half the window's resolution.
pub const WINDOW_PIXELS_PER_TEXEL: u32 = 2;
const INSIDE: u8 = 255;

/// The shadow of a picture: the coverage mask and what the shader needs to blur it and to place the player in it.
#[derive(Debug, Clone, PartialEq)]
pub struct VisionShadow {
	/// The mask's size in texels.
	pub width: u32,
	pub height: u32,
	/// One byte a texel, rows from the top.
	pub coverage: Vec<u8>,
	/// World picture pixels to a texel: the window's pixels per texel times the zoom (the world picture is the window times the zoom).
	pub picture_pixels_per_texel: f32,
	/// How far the picture's top left lies into its first texel, in picture pixels (the texel grid is anchored to the world, not to the picture,
	/// so a canvas and a window over it share the same texels).
	pub grid_shift: (f32, f32),
	/// The black's strength inside the shadow, 0 to 1 (`0.022 x viewConeOpacity`).
	pub alpha: f32,
}

impl VisionShadow {
	/// The mask of `triangles` (map squares on `level`) for the window of `window` pixels whose world picture `camera` makes, with the window
	/// at `zoom`.
	pub fn draw(
		triangles: &[Triangle],
		camera: &Camera,
		level: i32,
		window: (u32, u32),
		zoom: f64,
		alpha: f32,
	) -> VisionShadow {
		let picture_pixels_per_texel = f64::from(WINDOW_PIXELS_PER_TEXEL) * zoom;
		// pzr:dev D214 the mask's texels are anchored to the world picture's pixels, not to the window's corner, so a held canvas and the exact picture of a window over it use the same texels and the edge of the shadow does not shift when the camera pans
		let shift = |offset: i64| {
			offset as f64
				- (offset as f64 / picture_pixels_per_texel).floor() * picture_pixels_per_texel
		};
		let grid_shift = (shift(camera.offset_x), shift(camera.offset_y));
		let (width, height) = (
			((f64::from(window.0) * zoom + grid_shift.0) / picture_pixels_per_texel).ceil() as u32,
			((f64::from(window.1) * zoom + grid_shift.1) / picture_pixels_per_texel).ceil() as u32,
		);
		let mut coverage = vec![0u8; (width * height) as usize];
		let to_texel = |(x, y): (f64, f64)| {
			let pixel = camera.exact_to_pixels(camera.exact_position(x, y, f64::from(level)));
			(
				(pixel.0 + grid_shift.0) / picture_pixels_per_texel,
				(pixel.1 + grid_shift.1) / picture_pixels_per_texel,
			)
		};
		for triangle in triangles {
			let corners = [to_texel(triangle[0]), to_texel(triangle[1]), to_texel(triangle[2])];
			fill(&mut coverage, (width, height), corners);
		}
		VisionShadow {
			width,
			height,
			coverage,
			picture_pixels_per_texel: picture_pixels_per_texel as f32,
			grid_shift: (grid_shift.0 as f32, grid_shift.1 as f32),
			alpha,
		}
	}

	/// The mask as a shared value for the frame.
	pub fn shared(self) -> Arc<VisionShadow> {
		Arc::new(self)
	}

	/// Whether the texel is inside the shadow.
	pub fn covers(
		&self,
		x: u32,
		y: u32,
	) -> bool {
		x < self.width && y < self.height && self.coverage[(y * self.width + x) as usize] == INSIDE
	}
}

/// Fills the texels whose centre lies inside the triangle (corners in texels), a span of each row at a time: the row's centre line meets the triangle in
/// one stretch, and the texels whose centres lie in it are inside.
fn fill(
	coverage: &mut [u8],
	(width, height): (u32, u32),
	corners: [(f64, f64); 3],
) {
	if edge(corners[0], corners[1], corners[2]) == 0.0 {
		return;
	}
	let low_y = corners.iter().map(|c| c.1).fold(f64::INFINITY, f64::min);
	let high_y = corners.iter().map(|c| c.1).fold(f64::NEG_INFINITY, f64::max);
	let first_row = (low_y - 0.5).ceil().max(0.0) as i64;
	let last_row = ((high_y - 0.5).floor() as i64).min(i64::from(height) - 1);
	for row in first_row..=last_row {
		let Some((from, to)) = span_of_row(&corners, row as f64 + 0.5) else {
			continue;
		};
		let first = ((from - 0.5).ceil().max(0.0)) as i64;
		let last = ((to - 0.5).floor() as i64).min(i64::from(width) - 1);
		if first <= last {
			let start = row as usize * width as usize;
			coverage[start + first as usize..=start + last as usize].fill(INSIDE);
		}
	}
}

/// Where the horizontal line at `y` crosses the triangle: the leftmost and rightmost crossing of its three sides; `None` when it misses it.
fn span_of_row(
	corners: &[(f64, f64); 3],
	y: f64,
) -> Option<(f64, f64)> {
	let mut crossings = (f64::INFINITY, f64::NEG_INFINITY);
	for side in 0..3 {
		let (a, b) = (corners[side], corners[(side + 1) % 3]);
		let (low, high) = if a.1 <= b.1 {
			(a, b)
		} else {
			(b, a)
		};
		if y < low.1 || y > high.1 {
			continue;
		}
		let x = if high.1 == low.1 {
			// a side along the line itself: both its ends count
			crossings = (crossings.0.min(low.0.min(high.0)), crossings.1.max(low.0.max(high.0)));
			continue;
		} else {
			low.0 + (high.0 - low.0) * (y - low.1) / (high.1 - low.1)
		};
		crossings = (crossings.0.min(x), crossings.1.max(x));
	}
	(crossings.0 <= crossings.1).then_some(crossings)
}

/// Twice the signed area of the triangle a, b, p.
fn edge(
	a: (f64, f64),
	b: (f64, f64),
	p: (f64, f64),
) -> f64 {
	(b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::projection::{Camera, FollowedPosition};

	fn camera() -> Camera {
		Camera::following(
			FollowedPosition {
				x: 100.5,
				y: 100.5,
				level: 0.0,
			},
			1.0,
			640,
			360,
		)
	}

	#[test]
	fn a_triangle_around_the_player_covers_the_texels_at_the_middle_of_the_window() {
		let around = [(97.0, 97.0), (106.0, 97.0), (97.0, 106.0)];
		let shadow = VisionShadow::draw(&[around], &camera(), 0, (640, 360), 1.0, 0.066);
		assert!(shadow.covers(160, 90), "under the player");
		assert!(!shadow.covers(2, 2), "the far corner of the picture");
		assert_eq!((shadow.width, shadow.height), (320, 180));
	}

	#[test]
	fn no_triangle_leaves_the_mask_empty() {
		let shadow = VisionShadow::draw(&[], &camera(), 0, (640, 360), 1.0, 0.066);
		assert!(shadow.coverage.iter().all(|c| *c == 0));
	}

	#[test]
	fn a_texel_is_two_window_pixels_wide_and_so_wider_in_a_zoomed_out_picture() {
		let near = VisionShadow::draw(&[], &camera(), 0, (640, 360), 1.0, 0.066);
		let far = VisionShadow::draw(&[], &camera(), 0, (640, 360), 2.0, 0.066);
		assert_eq!(near.picture_pixels_per_texel, 2.0);
		assert_eq!(far.picture_pixels_per_texel, 4.0);
	}

	/// The per-texel rule the spans replace: a texel is inside when its centre is on the inner side of all three sides.
	fn texels_inside_by_the_edge_rule(
		size: (u32, u32),
		corners: [(f64, f64); 3],
	) -> Vec<u8> {
		let area = edge(corners[0], corners[1], corners[2]);
		let mut coverage = vec![0u8; (size.0 * size.1) as usize];
		if area == 0.0 {
			return coverage;
		}
		for y in 0..size.1 {
			for x in 0..size.0 {
				let centre = (f64::from(x) + 0.5, f64::from(y) + 0.5);
				let inside =
					(0..3).all(|i| edge(corners[i], corners[(i + 1) % 3], centre) * area >= 0.0);
				if inside {
					coverage[(y * size.0 + x) as usize] = INSIDE;
				}
			}
		}
		coverage
	}

	/// A few thousand triangles of every size and shape, some reaching beyond the mask: the spans fill the texels the edge rule does, but for a
	/// texel whose centre lies on a side to within rounding.
	#[test]
	fn the_spans_fill_the_texels_the_edge_rule_fills() {
		let size = (64u32, 48u32);
		let mut seed = 0x2545_f491_4f6c_dd1d_u64;
		let mut next = || {
			seed ^= seed << 13;
			seed ^= seed >> 7;
			seed ^= seed << 17;
			(seed >> 11) as f64 / (1u64 << 53) as f64
		};
		let mut differing_texels = 0usize;
		for _ in 0..3000 {
			let mut corner = || (next() * 140.0 - 38.0, next() * 110.0 - 31.0);
			let corners = [corner(), corner(), corner()];
			let mut spans = vec![0u8; (size.0 * size.1) as usize];
			fill(&mut spans, size, corners);
			let by_edges = texels_inside_by_the_edge_rule(size, corners);
			differing_texels += spans.iter().zip(&by_edges).filter(|(a, b)| a != b).count();
		}
		assert!(differing_texels < 30, "{differing_texels} texels of 9 million differ");
	}
}

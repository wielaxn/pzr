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
		let (width, height) = (
			window.0.div_ceil(WINDOW_PIXELS_PER_TEXEL),
			window.1.div_ceil(WINDOW_PIXELS_PER_TEXEL),
		);
		let picture_pixels_per_texel = f64::from(WINDOW_PIXELS_PER_TEXEL) * zoom;
		let mut coverage = vec![0u8; (width * height) as usize];
		let to_texel = |(x, y): (f64, f64)| {
			let pixel = camera.exact_to_pixels(camera.exact_position(x, y, f64::from(level)));
			(pixel.0 / picture_pixels_per_texel, pixel.1 / picture_pixels_per_texel)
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

/// Fills the texels whose centre lies inside the triangle (corners in texels).
fn fill(
	coverage: &mut [u8],
	(width, height): (u32, u32),
	corners: [(f64, f64); 3],
) {
	let area = edge(corners[0], corners[1], corners[2]);
	if area == 0.0 {
		return;
	}
	let low_x = corners.iter().map(|c| c.0).fold(f64::INFINITY, f64::min).floor().max(0.0) as i64;
	let low_y = corners.iter().map(|c| c.1).fold(f64::INFINITY, f64::min).floor().max(0.0) as i64;
	let high_x = (corners.iter().map(|c| c.0).fold(f64::NEG_INFINITY, f64::max).ceil() as i64)
		.min(i64::from(width) - 1);
	let high_y = (corners.iter().map(|c| c.1).fold(f64::NEG_INFINITY, f64::max).ceil() as i64)
		.min(i64::from(height) - 1);
	for y in low_y..=high_y {
		for x in low_x..=high_x {
			let centre = (x as f64 + 0.5, y as f64 + 0.5);
			let inside =
				(0..3).all(|i| edge(corners[i], corners[(i + 1) % 3], centre) * area >= 0.0);
			if inside {
				coverage[(y as u32 * width + x as u32) as usize] = INSIDE;
			}
		}
	}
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
}

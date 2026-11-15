//! Keeping pictures inside what the GPU can make: no texture side is larger than the device's limit, so a window picture (the window's
//! size times the zoom) that is larger is shown at the largest zoom whose picture fits.

use pz_render_shared::frame::{CanvasBudget, WorldRect, canvas_area};
use pz_render_shared::view::ViewDescription;

/// The most times the zoom is lowered a little more when rounding the picture's size still leaves a side over the limit.
const MAX_NUDGES: u32 = 8;
/// How much of the zoom a nudge takes away (one in a thousand).
const NUDGE_FACTOR: f64 = 0.999;

/// Whether a texture of `area`'s size can be made on a device whose largest texture side is `limit`.
pub fn fits_texture(
	area: &WorldRect,
	limit: u32,
) -> bool {
	area.width <= i64::from(limit) && area.height <= i64::from(limit)
}

/// The rectangle of the canvas drawn around `window`: the budget's, or the window itself when the budget's would be larger than the
/// device allows.
pub fn larger_area(
	window: &WorldRect,
	budget: &CanvasBudget,
	limit: u32,
) -> WorldRect {
	let area = canvas_area(window, budget);
	if fits_texture(&area, limit) {
		area
	} else {
		*window
	}
}

/// A size no side of which is larger than `limit`.
pub fn size_within_limit(
	size: (u32, u32),
	limit: u32,
) -> (u32, u32) {
	(size.0.min(limit), size.1.min(limit))
}

/// The description to draw: `view` itself when its window picture fits the limit (the picture is then the one a bigger texture would
/// give), else the same camera at the largest zoom whose picture fits.
pub fn fit_view_to_limit(
	view: ViewDescription,
	limit: u32,
) -> ViewDescription {
	if fits_texture(&view.picture_area(), limit) {
		return view;
	}
	let longest_side = view.target_size.0.max(view.target_size.1).max(1);
	let mut fitted = ViewDescription {
		zoom: f64::from(limit) / f64::from(longest_side),
		..view
	};
	for _ in 0..MAX_NUDGES {
		if fits_texture(&fitted.picture_area(), limit) {
			break;
		}
		fitted.zoom *= NUDGE_FACTOR;
	}
	fitted
}

#[cfg(test)]
mod tests {
	use super::*;
	use pz_render_shared::projection::FollowedPosition;
	use pz_render_shared::scene::Facing;
	use pz_render_shared::view::Lighting;

	fn view(
		size: (u32, u32),
		zoom: f64,
	) -> ViewDescription {
		ViewDescription {
			player: 0,
			camera: FollowedPosition {
				x: 10_500.5,
				y: 9_200.25,
				level: 0.0,
			},
			facing: Facing::South,
			zoom,
			target_size: size,
			lighting: Lighting::Off,
			character_place: None,
			pose_serial: 0,
			flagged: None,
		}
	}

	#[test]
	fn a_picture_that_fits_is_left_exactly_as_it_is() {
		for (size, zoom, limit) in [
			((1280, 720), 1.0, 1024 * 2),
			((1280, 720), 1.5, 2048),
			((3840, 2160), 2.0, 8192),
			((3840, 2160), 0.5, 2048),
		] {
			let wanted = view(size, zoom);
			assert_eq!(fit_view_to_limit(wanted, limit), wanted, "{size:?} at {zoom} in {limit}");
		}
	}

	#[test]
	fn a_picture_wider_than_the_limit_is_shown_at_the_largest_zoom_that_fits() {
		let fitted = fit_view_to_limit(view((3840, 2160), 2.5), 8192);
		let picture = fitted.picture_area();
		assert!(fits_texture(&picture, 8192), "{picture:?}");
		assert_eq!(picture.width, 8192);
		assert!(fitted.zoom < 2.5 && fitted.zoom > 2.1, "{}", fitted.zoom);
	}

	#[test]
	fn a_lowered_limit_fits_every_zoom_and_keeps_the_rest_of_the_camera() {
		for limit in [1024, 1500, 2048] {
			for zoom in [0.5, 1.0, 1.25, 1.5, 1.75, 2.0, 2.5] {
				let wanted = view((1280, 720), zoom);
				let fitted = fit_view_to_limit(wanted, limit);
				assert!(fits_texture(&fitted.picture_area(), limit), "limit {limit} zoom {zoom}");
				assert!(fitted.zoom <= zoom);
				assert_eq!(
					(fitted.camera, fitted.target_size),
					(wanted.camera, wanted.target_size)
				);
			}
		}
	}

	#[test]
	fn a_tall_window_is_limited_by_its_height() {
		let fitted = fit_view_to_limit(view((600, 2000), 2.0), 2048);
		let picture = fitted.picture_area();
		assert!(picture.height <= 2048 && picture.width <= 2048, "{picture:?}");
		assert_eq!(picture.height, 2048);
	}

	#[test]
	fn the_larger_canvas_is_the_window_when_the_limit_is_too_small_for_it() {
		let window = WorldRect {
			left: 5,
			top: 7,
			width: 1000,
			height: 600,
		};
		let roomy = larger_area(&window, &CanvasBudget::FULL, 8192);
		assert!(roomy.width > window.width && fits_texture(&roomy, 8192));
		assert_eq!(larger_area(&window, &CanvasBudget::FULL, 1024), window);
	}

	#[test]
	fn a_size_is_cut_to_the_limit() {
		assert_eq!(size_within_limit((3840, 2160), 2048), (2048, 2048));
		assert_eq!(size_within_limit((1280, 720), 2048), (1280, 720));
	}
}

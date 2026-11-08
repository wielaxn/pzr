//! Which part of the world a canvas holds and which part of it is drawn again.

use crate::frame::{CanvasBudget, WorldRect};
use crate::view::PixelRegion;

/// A canvas is drawn again in part when the part that changed is at most this share of it (two fifths); a larger part costs little more
/// to draw whole.
const REDRAW_AT_MOST_PERCENT: i64 = 40;

/// The region of the world as pixels of a canvas that lies at `area`, or `None` when it is larger than the share worth redrawing.
pub fn region_in_canvas(
	region: &WorldRect,
	area: &WorldRect,
) -> Option<PixelRegion> {
	let left = (region.left - area.left).max(0);
	let top = (region.top - area.top).max(0);
	let right = (region.right() - area.left).min(area.width);
	let bottom = (region.bottom() - area.top).min(area.height);
	if right <= left || bottom <= top {
		return None;
	}
	let share = (right - left) * (bottom - top) * 100 / (area.width * area.height);
	(share <= REDRAW_AT_MOST_PERCENT).then_some(PixelRegion {
		x: left as u32,
		y: top as u32,
		width: (right - left) as u32,
		height: (bottom - top) as u32,
	})
}

/// The world rectangle of the canvas for a window picture: the window's with a margin of half of it on every side (a quarter on a reduced
/// budget), as far as the largest canvas side allows.
pub fn canvas_area(
	window: &WorldRect,
	budget: &CanvasBudget,
) -> WorldRect {
	let margin_x = margin_for(window.width, budget);
	let margin_y = margin_for(window.height, budget);
	WorldRect {
		left: window.left - margin_x,
		top: window.top - margin_y,
		width: window.width + 2 * margin_x,
		height: window.height + 2 * margin_y,
	}
}

fn margin_for(
	side: i64,
	budget: &CanvasBudget,
) -> i64 {
	((i64::from(budget.max_canvas_side) - side) / 2).clamp(0, side / budget.margin_divisor)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn rect(
		width: i64,
		height: i64,
	) -> WorldRect {
		WorldRect {
			left: 1000,
			top: 2000,
			width,
			height,
		}
	}

	#[test]
	fn the_canvas_has_half_a_window_of_margin_on_every_side() {
		let canvas = canvas_area(&rect(1920, 1080), &CanvasBudget::FULL);
		assert_eq!(
			canvas,
			WorldRect {
				left: 40,
				top: 1460,
				width: 3840,
				height: 2160
			}
		);
		assert!(canvas.contains(&rect(1920, 1080)));
	}

	fn area_at_origin() -> WorldRect {
		WorldRect {
			left: 1000,
			top: 2000,
			width: 3840,
			height: 2160,
		}
	}

	#[test]
	fn a_small_changed_region_is_a_part_of_the_canvas_in_its_own_pixels() {
		let region = WorldRect {
			left: 1100,
			top: 2050,
			width: 66,
			height: 226,
		};
		let part = region_in_canvas(&region, &area_at_origin()).expect("a small part");
		assert_eq!(
			part,
			PixelRegion {
				x: 100,
				y: 50,
				width: 66,
				height: 226
			}
		);
	}

	#[test]
	fn a_region_that_is_most_of_the_canvas_is_not_worth_redrawing_and_one_outside_it_is_nothing() {
		let area = area_at_origin();
		assert!(region_in_canvas(&area, &area).is_none());
		let outside = WorldRect {
			left: 0,
			top: 0,
			width: 10,
			height: 10,
		};
		assert!(region_in_canvas(&outside, &area).is_none());
		let edge = WorldRect {
			left: 4800,
			top: 4100,
			width: 100,
			height: 100,
		};
		let part = region_in_canvas(&edge, &area).expect("the part inside");
		assert_eq!((part.x + part.width, part.y + part.height), (3840, 2160));
	}

	#[test]
	fn a_large_window_gets_less_margin_and_the_canvas_stays_within_the_gpu_limit() {
		let side = i64::from(CanvasBudget::FULL.max_canvas_side);
		let canvas = canvas_area(&rect(6000, 3000), &CanvasBudget::FULL);
		assert!(canvas.width <= side && canvas.height <= side);
		assert!(canvas.contains(&rect(6000, 3000)));
		assert_eq!(canvas_area(&rect(9000, 4000), &CanvasBudget::FULL).width, 9000);
	}

	#[test]
	fn a_reduced_budget_gives_a_quarter_window_of_margin_within_the_smaller_side() {
		let canvas = canvas_area(&rect(1920, 1080), &CanvasBudget::REDUCED);
		assert_eq!(
			canvas,
			WorldRect {
				left: 520,
				top: 1730,
				width: 2880,
				height: 1620
			}
		);
		let large = canvas_area(&rect(3840, 2160), &CanvasBudget::REDUCED);
		assert!(large.contains(&rect(3840, 2160)));
		assert!(large.width <= 4096 && large.height <= 4096);
	}

	#[test]
	fn the_budget_of_a_fake_small_gpu_limit_is_the_reduced_one_and_the_canvas_fits_it() {
		let budget = CanvasBudget::choose(4096, Some(16 * 1024 * 1024 * 1024));
		assert_eq!(budget, CanvasBudget::REDUCED);
		let canvas = canvas_area(&rect(1920, 1080), &budget);
		assert!(canvas.width <= i64::from(budget.max_canvas_side));
	}
}

//! A rectangle of window pixels and its cut by the window (spec render.aimring.place.001, AR9).

/// A rectangle in window pixels: the top-left corner and the size. The corner may lie outside the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PixelRect {
	pub left: i32,
	pub top: i32,
	pub width: i32,
	pub height: i32,
}

impl PixelRect {
	/// The one past the last column.
	pub fn right(&self) -> i32 {
		self.left + self.width
	}

	/// The one past the last row.
	pub fn bottom(&self) -> i32 {
		self.top + self.height
	}

	/// The part of the rectangle that lies in a window of this size, or nothing when none does (AR9: the window cuts the picture).
	pub fn clipped_to_window(
		&self,
		window: (u32, u32),
	) -> Option<PixelRect> {
		let left = self.left.max(0);
		let top = self.top.max(0);
		let right = self.right().min(i32::try_from(window.0).unwrap_or(i32::MAX));
		let bottom = self.bottom().min(i32::try_from(window.1).unwrap_or(i32::MAX));
		(right > left && bottom > top).then_some(PixelRect {
			left,
			top,
			width: right - left,
			height: bottom - top,
		})
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_rectangle_inside_the_window_is_kept_whole() {
		let rect = PixelRect {
			left: 836,
			top: 171,
			width: 128,
			height: 256,
		};
		assert_eq!(rect.clipped_to_window((1280, 720)), Some(rect));
	}

	#[test]
	fn the_window_cuts_the_edges_and_drops_a_rectangle_outside() {
		let rect = PixelRect {
			left: 1211,
			top: -20,
			width: 128,
			height: 256,
		};
		let cut = rect.clipped_to_window((1280, 720)).expect("part of it is inside");
		assert_eq!((cut.left, cut.top, cut.right(), cut.bottom()), (1211, 0, 1280, 236));
		let outside = PixelRect {
			left: 1280,
			..rect
		};
		assert_eq!(outside.clipped_to_window((1280, 720)), None);
	}
}

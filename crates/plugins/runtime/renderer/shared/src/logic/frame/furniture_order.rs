//! Q115: which furniture of the square order goes back to the late pass.
//!
//! With the look-only switch on, furniture and other translucent tiles are painted in square order, so grass in front of a crate cannot cut
//! holes in it. That is wrong where two late-pass sprites of different squares meet (a plastic chair and the table leg beside it): the
//! late pass lets the later one cover the earlier one, and the sub-pixel fixes of the chair leg were made for that order. So furniture that
//! shares a drawn pixel with another sprite of the late pass, or with other furniture, of another square keeps the stock's late pass.

use std::sync::Arc;

use crate::projection::PixelRect;
use crate::sprites::SpriteImage;

/// A sprite that is in the late pass, or is furniture that may be.
pub(super) struct LateCandidate {
	/// The square it stands on; sprites of one square never decide for each other.
	pub tile: (i32, i32, i32),
	pub rect: PixelRect,
	pub image: Arc<SpriteImage>,
	/// Furniture of the square order (it may go back), as against a sprite that is late whatever the switch says.
	pub is_furniture: bool,
}

/// For each candidate, whether it paints in the late pass: every sprite that is late whatever the switch says, and the furniture that shares
/// a drawn pixel with another candidate of another square on the same level.
pub(super) fn paints_late(candidates: &[LateCandidate]) -> Vec<bool> {
	let mut by_left: Vec<usize> = (0..candidates.len()).collect();
	by_left.sort_by(|&a, &b| candidates[a].rect.left.total_cmp(&candidates[b].rect.left));
	let mut late: Vec<bool> = candidates.iter().map(|c| !c.is_furniture).collect();
	for (position, &first) in by_left.iter().enumerate() {
		let a = &candidates[first];
		let right_edge = a.rect.left + a.rect.width;
		for &second in &by_left[position + 1..] {
			let b = &candidates[second];
			if b.rect.left >= right_edge {
				break;
			}
			if !(a.is_furniture || b.is_furniture) || !meet(a, b) {
				continue;
			}
			late[first] = true;
			late[second] = true;
		}
	}
	late
}

fn meet(
	a: &LateCandidate,
	b: &LateCandidate,
) -> bool {
	a.tile != b.tile && a.tile.2 == b.tile.2 && share_a_drawn_pixel(a, b)
}

fn share_a_drawn_pixel(
	a: &LateCandidate,
	b: &LateCandidate,
) -> bool {
	let left = a.rect.left.max(b.rect.left) as i32;
	let right = (a.rect.left + a.rect.width).min(b.rect.left + b.rect.width) as i32;
	let top = a.rect.top.max(b.rect.top) as i32;
	let bottom = (a.rect.top + a.rect.height).min(b.rect.top + b.rect.height) as i32;
	(top..bottom).any(|y| (left..right).any(|x| drawn_at(a, x, y) && drawn_at(b, x, y)))
}

fn drawn_at(
	candidate: &LateCandidate,
	x: i32,
	y: i32,
) -> bool {
	let image = &candidate.image;
	let column = x - candidate.rect.left as i32;
	let row = y - candidate.rect.top as i32;
	if column < 0 || row < 0 || column >= image.width as i32 || row >= image.height as i32 {
		return false;
	}
	let alpha = image.rgba[(row as usize * image.width as usize + column as usize) * 4 + 3];
	alpha > 0
}

#[cfg(test)]
mod tests {
	use super::*;

	fn square_image(size: u32) -> Arc<SpriteImage> {
		Arc::new(SpriteImage {
			name: "test".to_owned(),
			width: size,
			height: size,
			offset: (0, 0),
			frame: (0, 0),
			rgba: vec![255; (size * size * 4) as usize],
			depth: None,
			drawn_at_zero: Vec::new(),
		})
	}

	fn candidate(
		tile: (i32, i32, i32),
		left: f64,
		is_furniture: bool,
	) -> LateCandidate {
		LateCandidate {
			tile,
			rect: PixelRect {
				left,
				top: 0.0,
				width: 10.0,
				height: 10.0,
			},
			image: square_image(10),
			is_furniture,
		}
	}

	#[test]
	fn lone_furniture_goes_to_the_square_order() {
		let candidates = [candidate((0, 0, 0), 0.0, true), candidate((5, 0, 0), 50.0, false)];
		assert_eq!(paints_late(&candidates), [false, true]);
	}

	#[test]
	fn furniture_meeting_other_furniture_or_a_late_sprite_stays_late() {
		let pair = [candidate((0, 0, 0), 0.0, true), candidate((1, 0, 0), 5.0, true)];
		assert_eq!(paints_late(&pair), [true, true]);
		let beside_a_window = [candidate((0, 0, 0), 0.0, true), candidate((1, 0, 0), 9.0, false)];
		assert_eq!(paints_late(&beside_a_window), [true, true]);
	}

	#[test]
	fn sprites_of_one_square_or_of_other_levels_do_not_decide_for_each_other() {
		let same_square = [candidate((0, 0, 0), 0.0, true), candidate((0, 0, 0), 5.0, true)];
		assert_eq!(paints_late(&same_square), [false, false]);
		let other_level = [candidate((0, 0, 0), 0.0, true), candidate((1, 0, 1), 5.0, false)];
		assert_eq!(paints_late(&other_level), [false, true]);
	}
}

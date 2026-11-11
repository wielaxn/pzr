//! The rectangle of the screen a player's world picture and fade cover (spec/ui/render-stage.md G5).

use crate::types::pixel_rect::PixelRect;

/// The rectangle of `player` (0 to 3) on a screen of `screen` pixels with `players` active players: the whole screen for one, the left and
/// right halves for two, quarters for three or four (left and right by the player's parity, top and bottom by whether the player is below the
/// second). The halves are integer divisions.
pub fn player_rectangle(
	player: usize,
	players: usize,
	screen: (u32, u32),
) -> PixelRect {
	let (width, height) = (screen.0 as i32, screen.1 as i32);
	let half_width = width / 2;
	let half_height = height / 2;
	PixelRect {
		x: if player % 2 == 1 {
			half_width
		} else {
			0
		},
		y: if player >= 2 {
			half_height
		} else {
			0
		},
		width: if players > 1 {
			half_width
		} else {
			width
		},
		height: if players > 2 {
			half_height
		} else {
			height
		},
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	/// G5: the getters of the oracle's menu (one player) for players 0 to 3: left is half the width for players 1 and 3, top half the height for 2
	/// and 3, and the size stays the whole screen.
	#[test]
	fn one_player_has_the_screen_but_the_getters_still_place_the_other_slots() {
		let rectangles: Vec<_> = (0..4).map(|p| player_rectangle(p, 1, (1280, 720))).collect();
		assert_eq!((rectangles[0].x, rectangles[0].y), (0, 0));
		assert_eq!((rectangles[1].x, rectangles[1].y), (640, 0));
		assert_eq!((rectangles[2].x, rectangles[2].y), (0, 360));
		assert_eq!((rectangles[3].x, rectangles[3].y), (640, 360));
		assert!(rectangles.iter().all(|r| (r.width, r.height) == (1280, 720)));
	}

	#[test]
	fn two_players_split_the_width_and_four_split_both() {
		let two = player_rectangle(1, 2, (1281, 720));
		assert_eq!((two.x, two.width, two.height), (640, 640, 720));
		let four = player_rectangle(3, 4, (1280, 720));
		assert_eq!((four.x, four.y, four.width, four.height), (640, 360, 640, 360));
	}
}

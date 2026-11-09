//! Where a local player's picture lies in the window and how big the off-screen picture is (spec `camera.view.*`, rules V2 and V3 of
//! `spec/render/camera.md`).

pub use crate::types::viewport::Viewport;
pub use crate::types::window_size::WindowSize;

/// V2: the viewport of local player `player_index` (0 to 3) when `player_count` players share a window of `window` pixels. One player
/// has the whole window, two share two columns, three or four share quadrants (player 0 top left, 1 top right, 2 bottom left, 3 bottom
/// right). Halves are integer divisions.
pub fn player_viewport(
	player_index: usize,
	player_count: usize,
	window: WindowSize,
) -> Viewport {
	let (window_width, window_height) = (window.0 as i32, window.1 as i32);
	let width = if player_count > 1 {
		window_width / 2
	} else {
		window_width
	};
	let height = if player_count > 2 {
		window_height / 2
	} else {
		window_height
	};
	let in_right_column = player_index == 1 || player_index == 3;
	let in_bottom_row = player_index == 2 || player_index == 3;
	Viewport {
		left: if in_right_column {
			window_width / 2
		} else {
			0
		},
		top: if in_bottom_row {
			window_height / 2
		} else {
			0
		},
		width,
		height,
	}
}

/// V3: the size of the off-screen picture in world units, the viewport times the zoom, each side cut to a whole number. It is worked
/// out in 32-bit floats: a 1920 wide window at a level of 1.25 gives 1600 where double arithmetic gives 1599.
pub fn offscreen_size(
	viewport: Viewport,
	zoom: f32,
) -> (i32, i32) {
	((viewport.width as f32 * zoom) as i32, (viewport.height as f32 * zoom) as i32)
}

#[cfg(test)]
mod tests {
	use super::*;

	const WINDOW: WindowSize = (1280, 720);

	#[test]
	fn one_player_has_the_whole_window() {
		let viewport = player_viewport(0, 1, WINDOW);
		assert_eq!(
			viewport,
			Viewport {
				left: 0,
				top: 0,
				width: 1280,
				height: 720
			}
		);
	}

	#[test]
	fn two_players_share_two_columns() {
		let left = player_viewport(0, 2, WINDOW);
		let right = player_viewport(1, 2, WINDOW);
		assert_eq!((left.left, left.width, left.height), (0, 640, 720));
		assert_eq!((right.left, right.top, right.width, right.height), (640, 0, 640, 720));
	}

	#[test]
	fn three_or_four_players_get_quadrants() {
		let corners: Vec<(i32, i32)> = (0..4)
			.map(|player| {
				let viewport = player_viewport(player, 4, WINDOW);
				assert_eq!((viewport.width, viewport.height), (640, 360));
				(viewport.left, viewport.top)
			})
			.collect();
		assert_eq!(corners, [(0, 0), (640, 0), (0, 360), (640, 360)]);
		assert_eq!(player_viewport(2, 3, WINDOW).height, 360);
	}

	#[test]
	fn an_odd_window_halves_with_integer_division() {
		assert_eq!(player_viewport(1, 2, (1281, 721)).left, 640);
		assert_eq!(player_viewport(0, 2, (1281, 721)).width, 640);
	}

	/// Oracle `sizes` and `size_*` events: 1600 by 900 at 1.25 in a 1280 by 720 window.
	#[test]
	fn the_offscreen_size_is_the_viewport_times_the_zoom() {
		let viewport = player_viewport(0, 1, WINDOW);
		assert_eq!(offscreen_size(viewport, 1.25), (1600, 900));
		assert_eq!(offscreen_size(viewport, 1.0), (1280, 720));
	}

	/// Oracle `size_1920_out`: the window is 1920 wide, the level 1.25 reports 0.833333 and the picture is 1600 wide.
	#[test]
	fn the_offscreen_size_is_worked_out_in_single_precision() {
		let viewport = player_viewport(0, 1, (1920, 1080));
		let reported = 1.25_f32 * (1280.0_f32 / 1920.0_f32);
		assert_eq!(offscreen_size(viewport, reported).0, 1600);
	}
}

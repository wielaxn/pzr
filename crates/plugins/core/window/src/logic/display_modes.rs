//! The video modes of a display as the options screen lists them: each size once, the smallest picture first.

/// The sizes a display offers, each once (the refresh rates of one size are one entry), ordered by the number of pixels they cover, then by
/// width. The stock's list of a display runs in this order (oracle: the first call of `getScreenModes`, spec/ui/options.md O11).
pub fn modes_by_area(sizes: impl IntoIterator<Item = (u32, u32)>) -> Vec<(u32, u32)> {
	let mut modes: Vec<(u32, u32)> = Vec::new();
	for size in sizes {
		if !modes.contains(&size) {
			modes.push(size);
		}
	}
	modes.sort_by_key(|&(width, height)| (u64::from(width) * u64::from(height), width));
	modes
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_size_is_listed_once_whatever_its_refresh_rates() {
		let listed = modes_by_area([(1280, 720), (1280, 720), (640, 480)]);
		assert_eq!(listed, vec![(640, 480), (1280, 720)]);
	}

	#[test]
	fn the_order_is_by_pixels_covered_as_the_stocks_list_runs() {
		let stock_order = [
			(320, 200),
			(320, 240),
			(640, 350),
			(640, 400),
			(720, 400),
			(640, 480),
			(720, 480),
			(768, 480),
			(800, 500),
			(864, 486),
			(800, 600),
			(928, 580),
			(960, 600),
			(1024, 576),
			(1152, 720),
			(1280, 720),
		];
		let mut shuffled = stock_order.to_vec();
		shuffled.reverse();
		assert_eq!(modes_by_area(shuffled), stock_order.to_vec());
	}
}

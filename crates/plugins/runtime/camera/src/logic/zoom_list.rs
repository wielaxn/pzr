//! The zoom levels a player can step through (spec `camera.zoom.list.001`, rule Z1 of `spec/render/camera.md`).
//!
//! A zoom is a factor on the world area shown: bigger shows more. The list holds the levels largest first.
pub use crate::types::not_a_zoom_list::NotAZoomList;

/// Z1: the built-in levels in percent, largest first. The option text can only pick from these.
pub const BUILT_IN_PERCENTS: [u32; 10] = [250, 225, 200, 175, 150, 125, 100, 75, 50, 25];
/// Z1: the level that is always in the list.
const ALWAYS_PERCENT: u32 = 100;

/// A zoom list: the levels as factors, largest first, without duplicates.
#[derive(Debug, Clone, PartialEq)]
pub struct ZoomList {
	levels: Vec<f32>,
}

impl ZoomList {
	/// All ten built-in levels, 2.5 down to 0.25. A profile without a `zoomLevels2x` key has these.
	pub fn built_in() -> ZoomList {
		ZoomList::from_percents(&BUILT_IN_PERCENTS)
	}

	/// The levels the option text names (`50;75;125;150;175;200`). An element that is not in the built-in list is dropped, 100 is always
	/// added, duplicates are dropped and the result is sorted largest first; an empty text means all ten levels. One element that is not
	/// a whole number rejects the whole text, and the caller keeps the list it had.
	pub fn from_option_text(text: &str) -> Result<ZoomList, NotAZoomList> {
		if text.trim().is_empty() {
			return Ok(ZoomList::built_in());
		}
		let mut percents = vec![ALWAYS_PERCENT];
		for element in text.split(';') {
			let percent: u32 = element.trim().parse().map_err(|_| NotAZoomList {
				element: element.to_owned(),
			})?;
			if BUILT_IN_PERCENTS.contains(&percent) {
				percents.push(percent);
			}
		}
		percents.sort_unstable_by(|a, b| b.cmp(a));
		percents.dedup();
		Ok(ZoomList::from_percents(&percents))
	}

	/// Exactly the given factors, in the given order, with no filtering and no 100: what a script's own list does.
	pub fn from_levels(levels: Vec<f32>) -> ZoomList {
		ZoomList {
			levels,
		}
	}

	fn from_percents(percents: &[u32]) -> ZoomList {
		ZoomList {
			levels: percents.iter().map(|percent| *percent as f32 / 100.0).collect(),
		}
	}

	/// The levels, largest first.
	pub fn levels(&self) -> &[f32] {
		&self.levels
	}

	/// The largest level (the most zoomed out).
	pub fn max(&self) -> f32 {
		self.levels.first().copied().unwrap_or(1.0)
	}

	/// The smallest level (the most zoomed in).
	pub fn min(&self) -> f32 {
		self.levels.last().copied().unwrap_or(1.0)
	}

	/// Z2: the level a scroll from `from` picks: the next larger one for `del > 0`, the next smaller one for `del < 0`. `None` at the end
	/// of the list, and when `from` is not a level of the list.
	pub fn step_from(
		&self,
		from: f32,
		del: i32,
	) -> Option<f32> {
		let index = self.levels.iter().position(|level| *level == from)?;
		match del.signum() {
			1 => index.checked_sub(1).map(|larger| self.levels[larger]),
			-1 => self.levels.get(index + 1).copied(),
			_ => Some(from),
		}
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	fn levels(text: &str) -> Vec<f32> {
		ZoomList::from_option_text(text).expect("a list").levels().to_vec()
	}

	/// Oracle `zoom_list`: the built-in list walked out from 1.0 and in from 2.5.
	#[test]
	fn the_built_in_list_has_ten_levels() {
		let list = ZoomList::built_in();
		assert_eq!(list.levels(), [2.5, 2.25, 2.0, 1.75, 1.5, 1.25, 1.0, 0.75, 0.5, 0.25]);
		assert_eq!((list.min(), list.max()), (0.25, 2.5));
	}

	/// Oracle `levels_bad`: `75;125;110;200;75` gave 2.0, 1.25, 1.0, 0.75 (110 and the duplicate dropped, 100 added).
	#[test]
	fn an_unknown_percent_and_a_duplicate_are_dropped_and_one_hundred_is_added() {
		assert_eq!(levels("75;125;110;200;75"), [2.0, 1.25, 1.0, 0.75]);
	}

	/// Oracle `levels_default`: a fresh install writes `50;75;125;150;175;200`, seven levels from 0.5 to 2.0.
	#[test]
	fn the_fresh_install_list_has_seven_levels() {
		let list = ZoomList::from_option_text("50;75;125;150;175;200").expect("a list");
		assert_eq!(list.levels(), [2.0, 1.75, 1.5, 1.25, 1.0, 0.75, 0.5]);
		assert_eq!((list.min(), list.max()), (0.5, 2.0));
	}

	/// Oracle `levels_empty`: the empty text gave all ten levels.
	#[test]
	fn the_empty_text_means_all_ten_levels() {
		assert_eq!(ZoomList::from_option_text("").expect("a list"), ZoomList::built_in());
	}

	/// Oracle `levels_bad` (the second case): `75;abc;125` left the old text, one bad element rejects the whole.
	#[test]
	fn one_element_that_is_not_a_number_rejects_the_whole_text() {
		assert_eq!(
			ZoomList::from_option_text("75;abc;125"),
			Err(NotAZoomList {
				element: "abc".to_owned()
			})
		);
	}

	/// Oracle `levels_walk`: walking out from 1.0 on `75;125;200` gave 1.25, 2.0 and then stayed at 2.0.
	#[test]
	fn a_scroll_steps_from_the_target_and_stops_at_the_ends() {
		let list = ZoomList::from_option_text("75;125;200").expect("a list");
		assert_eq!(list.step_from(1.0, 1), Some(1.25));
		assert_eq!(list.step_from(1.25, 1), Some(2.0));
		assert_eq!(list.step_from(2.0, 1), None);
		assert_eq!(list.step_from(1.0, -1), Some(0.75));
		assert_eq!(list.step_from(0.75, -1), None);
		assert_eq!(list.step_from(1.0, 0), Some(1.0));
	}

	/// Oracle `setzoomlevels`: a script's list is taken as it is; a target that is not on it makes a scroll do nothing.
	#[test]
	fn a_scroll_from_a_target_off_the_list_does_nothing() {
		let list = ZoomList::from_levels(vec![1.75, 1.0]);
		assert_eq!(list.step_from(1.5, 1), None);
		assert_eq!(list.step_from(1.0, 1), Some(1.75));
	}
}

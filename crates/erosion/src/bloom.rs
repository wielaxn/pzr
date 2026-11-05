//! Flowering (spec `spec/data/erosion.md`, R37): bushes and plants of a flowering kind bloom in a window of the
//! summer that shifts with the square's magic number. All arithmetic is in 32-bit floats.

use crate::kinds::Kind;
use crate::season::{Season, SeasonOnDate};

/// R37: whether the kind is in bloom on this date, for a square with this magic number.
pub fn in_bloom(kind: &Kind, date: &SeasonOnDate, magic: f32) -> bool {
	if date.season != Season::Summer || !kind.flowers {
		return false;
	}
	let length = date.length as f32;
	let half = length / 2.0;
	let start_of_summer_part = half * magic;
	let remaining = length - start_of_summer_part;
	let today = date.day as f32 - start_of_summer_part;
	let window_end = remaining * kind.bloom_end;
	let window_start = remaining * kind.bloom_start;
	let part = (window_end - window_start) / 2.0;
	let shift = part * magic;
	let shifted_end = window_start + part + shift;
	let shifted_start = window_start + shift;
	shifted_start <= today && today <= shifted_end
}

#[cfg(test)]
mod tests;

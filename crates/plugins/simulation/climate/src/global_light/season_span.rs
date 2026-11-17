//! Where in the cycle of season colours a day is (spec weather WP18, step 2): two neighbouring seasons and how far from the first to the second.

/// The colour tables' season numbers: summer 0, fall 1, winter 2, spring 3.
pub const SUMMER: i32 = 0;
pub const FALL: i32 = 1;
pub const WINTER: i32 = 2;
pub const SPRING: i32 = 3;

/// A blend between two seasons' colours.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SeasonSpan {
	pub from: i32,
	pub to: i32,
	pub blend: f32,
}

/// The span for the manager's season id (1 spring, 2 summer, 3 second summer, 4 autumn, 5 winter) and how far through the season it is.
pub fn season_span(
	season_id: u8,
	progress: f32,
) -> SeasonSpan {
	let first_half = progress < 0.5;
	let (from, to, blend) = match season_id {
		2 => (SPRING, SUMMER, 0.5 + 0.5 * progress),
		3 => (SUMMER, FALL, 0.5 * progress),
		4 if first_half => (SUMMER, FALL, 0.5 + progress),
		4 => (FALL, WINTER, progress - 0.5),
		5 if first_half => (FALL, WINTER, 0.5 + progress),
		5 => (WINTER, SPRING, progress - 0.5),
		1 if first_half => (WINTER, SPRING, 0.5 + progress),
		1 => (SPRING, SUMMER, progress - 0.5),
		_ => (SUMMER, SUMMER, 0.0),
	};
	SeasonSpan {
		from,
		to,
		blend,
	}
}

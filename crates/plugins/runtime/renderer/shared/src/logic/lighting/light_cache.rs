//! The light grids of the last picture, kept for the next ones, and the rate the stock renews them at (`spec/render/lighting-grid.md` LG10).
//!
//! The stock's lighting engine works on a thread of its own at the rate of the client option `lightFPS` (5 to 60, default 15, the engine clamps 1 to
//! 120) and the picture reads the last result it finished. Here the grids are made on the scene thread, at most that many times a second: a picture
//! made between two renewals uses the last grids, so a frame costs no light work, and a change of the sky, of what the player has seen or of the
//! world shows at the next renewal, as it does in the stock (a square entering the view reaches its full light within a few renewals, LG12).

use std::sync::Arc;
use std::time::{Duration, Instant};

use pz_light::LightArea;

use super::sky::SkyColours;
use pz_world::Level;

use super::SquareLights;
use crate::scene::Facing;

/// The lighting engine's lowest and highest update rate in a second (LG10).
const LOWEST_UPDATES_PER_SECOND: u32 = 1;
const HIGHEST_UPDATES_PER_SECOND: u32 = 120;
/// How far beyond the squares a picture draws the kept grids reach, so that a camera that pans a few squares is served by the same grids.
pub const PAN_MARGIN_SQUARES: i32 = 8;

/// How often the light is renewed: `lightFPS`, kept between 1 and 120.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LightRate {
	updates_per_second: u32,
}

impl LightRate {
	pub fn new(updates_per_second: u32) -> LightRate {
		LightRate {
			updates_per_second: updates_per_second
				.clamp(LOWEST_UPDATES_PER_SECOND, HIGHEST_UPDATES_PER_SECOND),
		}
	}

	/// The time between two renewals.
	pub fn interval(self) -> Duration {
		Duration::from_secs_f64(1.0 / f64::from(self.updates_per_second))
	}
}

/// The stock's default `lightFPS`.
pub const DEFAULT_LIGHT_FPS: u32 = 15;

impl Default for LightRate {
	fn default() -> LightRate {
		LightRate::new(DEFAULT_LIGHT_FPS)
	}
}

/// Where the player was when the squares he can see were last added to the memory: while it is the same and the world is the same, they have nothing
/// new to add.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MarkedFor {
	pub position: (f64, f64),
	pub level: Level,
	pub facing: Facing,
	pub world_revision: u64,
}

/// Whether the memory is to be added to again: not while the player stands as he stood and the world is as it was, and not before one renewal has
/// passed since the last time (the stock sets its flags every frame but the light follows them at `lightFPS`, so a square seen between two renewals
/// shows at the next).
pub fn is_due_for_marking(
	last: Option<(MarkedFor, Instant)>,
	now_for: &MarkedFor,
	now: Instant,
	rate: LightRate,
) -> bool {
	match last {
		None => true,
		Some((marked, at)) => {
			marked != *now_for && now.saturating_duration_since(at) >= rate.interval()
		}
	}
}

/// What a set of grids was made from: if all of it is the same, they are still right.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LightInputs {
	pub sky: SkyColours,
	pub nudges_walls: bool,
	/// The number of squares the player has seen so far.
	pub seen_version: u64,
	/// The world's edit counter.
	pub world_revision: u64,
}

/// Grids made at some time for some squares from some inputs.
#[derive(Debug, Clone)]
pub struct KeptLights {
	pub lights: Arc<SquareLights>,
	pub inputs: LightInputs,
	/// The squares the grids were made for, level by level.
	pub areas: Vec<(Level, LightArea)>,
	pub made_at: Instant,
}

impl KeptLights {
	/// Whether these grids may light a picture of `areas` asked for at `now` from `inputs`: they reach every square of it, and either nothing
	/// they were made from has changed or they are younger than one renewal.
	pub fn serves(
		&self,
		inputs: &LightInputs,
		areas: &[(Level, LightArea)],
		now: Instant,
		rate: LightRate,
	) -> bool {
		let reaches = areas.iter().all(|(level, wanted)| {
			self.areas
				.iter()
				.any(|(kept_level, kept)| kept_level == level && contains(*kept, *wanted))
		});
		let is_current = self.inputs == *inputs;
		let is_young = now.saturating_duration_since(self.made_at) < rate.interval();
		reaches && (is_current || is_young)
	}
}

/// The areas a picture's grids are made for: the squares drawn, and the margin a panning camera moves into.
pub fn with_pan_margin(areas: &[(Level, LightArea)]) -> Vec<(Level, LightArea)> {
	areas.iter().map(|(level, area)| (*level, area.grown(PAN_MARGIN_SQUARES))).collect()
}

fn contains(
	outer: LightArea,
	inner: LightArea,
) -> bool {
	outer.low.0 <= inner.low.0
		&& outer.low.1 <= inner.low.1
		&& outer.high.0 >= inner.high.0
		&& outer.high.1 >= inner.high.1
}

#[cfg(test)]
mod tests {
	use pz_light::Light;

	use super::*;

	fn inputs(seen_version: u64) -> LightInputs {
		LightInputs {
			sky: SkyColours {
				ground: Light::grey(47),
				ambient: Light::grey(47),
				street_lights_are_on: false,
			},
			nudges_walls: true,
			seen_version,
			world_revision: 1,
		}
	}

	fn kept(
		made_at: Instant,
		seen_version: u64,
	) -> KeptLights {
		KeptLights {
			lights: Arc::new(SquareLights::everything_lit(Default::default())),
			inputs: inputs(seen_version),
			areas: vec![(0, LightArea::new((0, 0), (40, 40)))],
			made_at,
		}
	}

	const WANTED: [(Level, LightArea); 1] = [(
		0,
		LightArea {
			low: (5, 5),
			high: (30, 30),
		},
	)];

	#[test]
	fn lg10_the_rate_is_kept_between_one_and_120_updates_a_second() {
		assert_eq!(LightRate::new(0).interval(), Duration::from_secs(1));
		assert_eq!(LightRate::new(1_000).interval(), Duration::from_secs_f64(1.0 / 120.0));
		assert_eq!(LightRate::default().interval(), Duration::from_secs_f64(1.0 / 15.0));
	}

	#[test]
	fn grids_made_from_the_same_inputs_serve_any_later_picture_they_reach() {
		let then = Instant::now();
		let later = then + Duration::from_secs(60);
		assert!(kept(then, 3).serves(&inputs(3), &WANTED, later, LightRate::default()));
	}

	#[test]
	fn grids_younger_than_a_renewal_serve_a_picture_whose_inputs_changed_and_older_ones_do_not() {
		let then = Instant::now();
		let rate = LightRate::new(15);
		let grids = kept(then, 3);
		assert!(
			grids.serves(&inputs(4), &WANTED, then + Duration::from_millis(30), rate),
			"a square was seen 30 ms ago"
		);
		assert!(
			!grids.serves(&inputs(4), &WANTED, then + Duration::from_millis(80), rate),
			"80 ms is past the 67 ms renewal"
		);
	}

	#[test]
	fn grids_that_do_not_reach_the_picture_do_not_serve_it() {
		let then = Instant::now();
		let beyond = [(0, LightArea::new((30, 30), (50, 50)))];
		assert!(!kept(then, 3).serves(&inputs(3), &beyond, then, LightRate::default()));
		let other_level = [(1, LightArea::new((5, 5), (10, 10)))];
		assert!(!kept(then, 3).serves(&inputs(3), &other_level, then, LightRate::default()));
	}

	#[test]
	fn the_margin_grows_every_level_by_the_pan_margin() {
		let made = with_pan_margin(&WANTED);
		assert_eq!(made[0].1, LightArea::new((-3, -3), (38, 38)));
	}
}

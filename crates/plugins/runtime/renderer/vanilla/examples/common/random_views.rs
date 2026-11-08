//! Random cameras and rectangles of the world for the probes that check a picture against another way of drawing it.
//!
//! Included by the probes with `#[path = "common/random_views.rs"] mod random_views;`. Deterministic, so a difference names the camera that
//! reproduces it.

use pz_render_shared::frame::WorldRect;
use pz_render_shared::projection::FollowedPosition;
use pz_render_shared::scene::Facing;

pub const FACINGS: [Facing; 8] = [
	Facing::North,
	Facing::NorthEast,
	Facing::East,
	Facing::SouthEast,
	Facing::South,
	Facing::SouthWest,
	Facing::West,
	Facing::NorthWest,
];
/// How far from the scene's own camera a path may start, in squares.
const WANDER_SQUARES: f64 = 40.0;
/// The longest step of a path along one axis, in squares.
const LONGEST_STEP_SQUARES: f64 = 0.4;
/// One step in this many turns the player.
const TURN_ONE_STEP_IN: u64 = 8;
/// The smallest crop of a window, as a share of the window's width and height (one in this many).
const SMALLEST_CROP_SHARE: i64 = 4;
/// The most a rectangle reaches beyond a crop on one side, in world pixels (a window's edge to a canvas's).
const LONGEST_REACH_BEYOND_CROP: i64 = 700;

/// A small deterministic generator.
pub struct Dice(u64);

impl Dice {
	pub fn new(seed: u64) -> Dice {
		Dice(seed)
	}

	pub fn next(&mut self) -> u64 {
		self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
		self.0 >> 33
	}

	pub fn unit(&mut self) -> f64 {
		(self.next() % 1_000_000) as f64 / 1_000_000.0
	}

	/// A whole number from 0 up to but not including `limit`.
	pub fn below(
		&mut self,
		limit: i64,
	) -> i64 {
		(self.unit() * limit as f64) as i64
	}
}

/// Random paths of the camera and the facing: a few steps of a fraction of a square, the facing turning now and then, then a jump to
/// another place near the scene's own camera.
pub struct CameraWalk {
	pub dice: Dice,
	home: FollowedPosition,
	steps_per_path: usize,
	steps_made: usize,
	position: FollowedPosition,
	facing: Facing,
}

impl CameraWalk {
	pub fn new(
		home: FollowedPosition,
		facing: Facing,
		seed: u64,
		steps_per_path: usize,
	) -> Self {
		CameraWalk {
			dice: Dice::new(seed),
			home,
			steps_per_path,
			steps_made: 0,
			position: home,
			facing,
		}
	}

	/// The camera and facing of the next step.
	pub fn next_step(&mut self) -> (FollowedPosition, Facing) {
		if self.steps_made.is_multiple_of(self.steps_per_path) {
			self.position = FollowedPosition {
				x: self.home.x + (self.dice.unit() * 2.0 - 1.0) * WANDER_SQUARES,
				y: self.home.y + (self.dice.unit() * 2.0 - 1.0) * WANDER_SQUARES,
				level: self.home.level,
			};
			self.facing = FACINGS[self.dice.below(8) as usize];
		} else {
			self.position.x += (self.dice.unit() * 2.0 - 1.0) * LONGEST_STEP_SQUARES;
			self.position.y += (self.dice.unit() * 2.0 - 1.0) * LONGEST_STEP_SQUARES;
			if self.dice.next().is_multiple_of(TURN_ONE_STEP_IN) {
				self.facing = FACINGS[self.dice.below(8) as usize];
			}
		}
		self.steps_made += 1;
		(self.position, self.facing)
	}
}

/// A rectangle of the world with the crop inside it and a random reach beyond the crop on every side.
pub fn window_around(
	crop: &WorldRect,
	dice: &mut Dice,
) -> WorldRect {
	let mut reach = || dice.below(LONGEST_REACH_BEYOND_CROP);
	let (left, top, right, bottom) = (reach(), reach(), reach(), reach());
	WorldRect {
		left: crop.left - left,
		top: crop.top - top,
		width: crop.width + left + right,
		height: crop.height + top + bottom,
	}
}

/// A random part of the window, at least a share of its width and height.
pub fn crop_of(
	window: &WorldRect,
	dice: &mut Dice,
) -> WorldRect {
	let mut part = |whole: i64| {
		let smallest = whole / SMALLEST_CROP_SHARE;
		let size = smallest + dice.below(whole - smallest);
		(dice.below(whole - size), size)
	};
	let ((left, width), (top, height)) = (part(window.width), part(window.height));
	WorldRect {
		left: window.left + left,
		top: window.top + top,
		width,
		height,
	}
}

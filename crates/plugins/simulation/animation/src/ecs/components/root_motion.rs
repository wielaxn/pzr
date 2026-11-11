//! How far the clips move an actor in one update.

/// The movement the playing clips give in one update, in tiles, in the frame of the clip: `x` to the side, `y` forward (animation-clips
/// AC16, with the motion scale applied). The actor is moved by it turned by its body angle (`RootMotion::in_world`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RootMotion {
	pub local: [f32; 2],
	/// The part of `local` that comes from clips that turn the body themselves (the turn-around clips): it goes along the heading the
	/// turn began at, the rest along the body angle.
	pub turning: [f32; 2],
	/// The angle in radians the turning part's line is turned from the heading the turn began at, positive the way the body angle grows
	/// (`logic::turn_lean`).
	pub turn_lean: f32,
	/// The seconds of the update the movement was made in.
	pub seconds: f32,
	/// How far the playing clips turn the body in this update, in radians, positive towards the way the body angle grows (south from east),
	/// with the rotation scale applied, and the weight of the clips that turn it (the `getDeferredAngleDelta` and the
	/// `getDeferredRotationWeight` of the stock). The body angle itself is still the player plugin's.
	pub rotation: f32,
	pub rotation_weight: f32,
}

impl RootMotion {
	/// The length of the movement in tiles a second; 0 when no time has passed.
	pub fn speed(&self) -> f32 {
		if self.seconds <= 0.0 {
			return 0.0;
		}
		self.local[0].hypot(self.local[1]) / self.seconds
	}
}

impl RootMotion {
	/// The movement in the world's axes (east, south) for an actor whose body is turned `angle` radians from east towards south:
	/// forward goes along the body, the side movement to its right.
	///
	/// The sign and axis of the angle are measured, not specified: the stock's recorded movement of the walking, running, sneaking
	/// and turning player (`anim_loco2`) is this vector within 0.004 of a tile in every update (`tests/root_motion_turn.rs`).
	pub fn in_world(
		&self,
		angle: f32,
	) -> [f32; 2] {
		let (sin, cos) = angle.sin_cos();
		let [side, forward] = self.local;
		[forward * cos - side * sin, forward * sin + side * cos]
	}
}

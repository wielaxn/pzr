//! Where a sound or a listener is: position, velocity and orientation in world units.

/// Three numbers: a position in tiles (the level is the third), a velocity or a direction.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Vec3 {
	/// East-west.
	pub x: f32,
	/// North-south.
	pub y: f32,
	/// Level (height).
	pub z: f32,
}

impl Vec3 {
	/// A vector from its three numbers.
	pub const fn new(
		x: f32,
		y: f32,
		z: f32,
	) -> Vec3 {
		Vec3 {
			x,
			y,
			z,
		}
	}
}

/// The facing direction a pose has when nobody sets one: the orientation pair FMOD documents for a listener that does not turn.
const NEUTRAL_FORWARD: Vec3 = Vec3::new(0.0, 0.0, 1.0);
const NEUTRAL_UP: Vec3 = Vec3::new(0.0, 1.0, 0.0);

/// A sound source or a listener: where it is, how fast it moves and which way it faces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pose {
	/// Where it is.
	pub position: Vec3,
	/// How fast it moves, for the Doppler effect.
	pub velocity: Vec3,
	/// The direction it faces; must be a unit vector at a right angle to `up`.
	pub forward: Vec3,
	/// Its up direction; must be a unit vector at a right angle to `forward`.
	pub up: Vec3,
}

impl Pose {
	/// A pose at a position, standing still and facing the neutral direction.
	pub const fn at(
		x: f32,
		y: f32,
		z: f32,
	) -> Pose {
		Pose {
			position: Vec3::new(x, y, z),
			velocity: Vec3::new(0.0, 0.0, 0.0),
			forward: NEUTRAL_FORWARD,
			up: NEUTRAL_UP,
		}
	}
}

impl Default for Pose {
	fn default() -> Pose {
		Pose::at(0.0, 0.0, 0.0)
	}
}

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn a_pose_at_a_position_stands_still_and_faces_the_neutral_way() {
		let pose = Pose::at(3.0, 4.0, 1.0);
		assert_eq!(pose.position, Vec3::new(3.0, 4.0, 1.0));
		assert_eq!(pose.velocity, Vec3::default());
		assert_eq!(pose.forward, Vec3::new(0.0, 0.0, 1.0));
		assert_eq!(pose.up, Vec3::new(0.0, 1.0, 0.0));
	}
}

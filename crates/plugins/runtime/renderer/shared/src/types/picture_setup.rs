//! What is worked out of a request once and read by most of the stages.

use crate::projection::Camera;
use crate::world::cutaway::Player;
use crate::world::vision::Viewpoint;

/// The window, the world picture's camera and the player of one picture.
#[derive(Debug, Clone)]
pub struct PictureSetup {
	/// The window's size, which the world picture is scaled to.
	pub window: (u32, u32),
	/// The camera of the world picture (zoom 1, the picture's size).
	pub world_camera: Camera,
	pub player: Player,
	pub viewpoint: Viewpoint,
}

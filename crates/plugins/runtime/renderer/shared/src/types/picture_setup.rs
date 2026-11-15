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
	/// A character of the player stands in the picture's world (false for a free camera).
	pub has_character: bool,
	/// Where the camera looks, in squares, when that is not where the player stands (an aim pan); `None`: at the player.
	pub view_centre: Option<(f64, f64)>,
	/// How far above its level the character's feet are, in levels (a stairs, a fall); the viewpoint's level is the whole level.
	pub character_height: f64,
	/// The zoom factor of the window's camera.
	pub zoom: f32,
	/// The size of the window the picture is shown through, in the units of the world picture (the window's size times the zoom): for a canvas drawn
	/// around the window it is the window's and not the canvas's.
	pub window_units: (f32, f32),
}

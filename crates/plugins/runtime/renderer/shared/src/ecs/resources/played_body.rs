//! What the host tells the renderer about the body of the character it plays: the seam where the animation plugin's pose enters the drawing.

use crate::character_model::{BodyPose, BodySex};

/// The played character's body. The host sets it before each tick of the renderer's app; its defaults draw an unclothed male body in the bind pose,
/// facing the way the view's facing says.
#[derive(Debug, Clone, PartialEq)]
pub struct PlayedBody {
	pub sex: BodySex,
	/// The pose of the character (the animation plugin's `AnimationPose` over the clip store's skeleton); `None`: the bind pose.
	pub pose: Option<BodyPose>,
	/// The body angle in radians (east 0, south a quarter turn); `None`: the angle of the view's eight-way facing.
	pub angle: Option<f32>,
	/// The player aims (the aim key or the right mouse button is down): the tree fade flags every tree on the screen (spec tree-fade TF3 a).
	pub aiming: bool,
}

impl Default for PlayedBody {
	fn default() -> PlayedBody {
		PlayedBody {
			sex: BodySex::Male,
			pose: None,
			angle: None,
			aiming: false,
		}
	}
}

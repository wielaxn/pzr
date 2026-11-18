//! A character body that is not the played one: another person or a zombie the game has in its world and the window draws.

use std::sync::Arc;

use crate::character_model::{BodyPose, BodySex, CharacterLook};
use crate::projection::FollowedPosition;

/// One body of the game's world besides the played character's: where it stands, which way it faces, what it is dressed in and how its bones are
/// posed. The host lists them each frame; the window draws each over the picture of the world like the played body.
#[derive(Debug, Clone, PartialEq)]
pub struct OtherBody {
	/// Where the feet stand (`level` is the height above level 0, as for the played character).
	pub place: FollowedPosition,
	/// The body angle in radians (east 0, south a quarter turn).
	pub angle: f32,
	pub sex: BodySex,
	/// The generated body texture and the meshes drawn with it; `None`: the plain body.
	pub look: Option<Arc<CharacterLook>>,
	/// The pose of the bones from the animation; `None`: the bind pose.
	pub pose: Option<BodyPose>,
}

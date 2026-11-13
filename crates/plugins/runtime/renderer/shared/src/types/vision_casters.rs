//! What blocks the played character's sight around a picture, read when the picture was planned.

use crate::lighting::vision_shadow::ShadowCasters;

/// The sight-blocking edges and squares of the character's level around a picture's window. The vision polygon is cast from them (`vision-darkening.md`
/// VD7); a host that shows a held canvas casts it again for the camera of every pass, so the shadow stands where the character is in that pass.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VisionCasters {
	/// The level the casters were read on: the character's.
	pub level: i32,
	pub casters: ShadowCasters,
	/// The steps of black the polygon casts: the client option `viewConeOpacity` the picture was planned with.
	pub view_cone_opacity: f32,
}

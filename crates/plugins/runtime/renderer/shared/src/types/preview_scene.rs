//! What a model preview shows: a dressed character turned some way, in an animation, framed in the preview's rectangle.

use std::sync::Arc;

use crate::character_model::{BodySex, CharacterLook};

/// The animation a preview plays: a clip of the install (`Bob/Bob_Idle`) and how far into it the preview is.
#[derive(Clone, Debug, PartialEq)]
pub struct PreviewAnimation {
	pub clip: String,
	pub seconds: f32,
}

/// How the character is framed in the rectangle: the settings the Lua gives the preview element (spec/ui/drawing.md D38).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PreviewFraming {
	pub zoom: f32,
	pub x_offset: f32,
	/// The Lua's own vertical offset; none: the default lowering.
	pub y_offset: Option<f32>,
	pub isometric: bool,
}

/// One character of a preview.
#[derive(Clone, Debug)]
pub struct PreviewScene {
	/// The meshes and body texture of the character's clothes, hair and skin; none: the plain body.
	pub look: Option<Arc<CharacterLook>>,
	pub sex: BodySex,
	/// The way the character faces: east is 0 and south a quarter turn (radians), seen from the south; south faces the viewer.
	pub angle: f32,
	pub animation: Option<PreviewAnimation>,
	pub framing: PreviewFraming,
}

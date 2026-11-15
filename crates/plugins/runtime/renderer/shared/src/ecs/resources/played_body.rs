//! What the host tells the renderer about the body of the character it plays: the seam where the animation plugin's pose enters the drawing.

use std::sync::Arc;

use crate::character_model::{BodyPose, BodySex, CharacterLook};

/// The played character's body. The host sets it before each tick of the renderer's app; its defaults draw an unclothed male body in the bind pose,
/// facing the way the view's facing says.
#[derive(Debug, Clone, PartialEq)]
pub struct PlayedBody {
	pub sex: BodySex,
	/// The pose of the character (the animation plugin's `AnimationPose` over the clip store's skeleton); `None`: the bind pose.
	pub pose: Option<BodyPose>,
	/// The body angle in radians (east 0, south a quarter turn); `None`: the angle of the view's eight-way facing.
	pub angle: Option<f32>,
	/// The direction the character looks in, a unit vector on the map (east, south), as the vision rules give it for the frame (the body angle plus the twist,
	/// between the last two updates): the axis of the vision polygon's shadow (`vision-smooth.md` VS2, V37 f). `None`: the view's eight-way facing.
	pub view_axis: Option<(f64, f64)>,
	/// The player aims (the aim key or the right mouse button is down): the tree fade flags every tree on the screen (spec tree-fade TF3 a).
	pub aiming: bool,
	/// The hands hold an aimed firearm (a pistol, revolver, rifle or shotgun): the aim shows the reticle and not the ring (aim marker AR15).
	pub aimed_firearm: bool,
	/// The player's chance to hit at the pointer, 0 to 100 percent, which spreads the reticle's arcs. `None` until the combat plugin gives one:
	/// the reticle then stands at the stock's no-target spread (chance 0).
	pub hit_chance: Option<f32>,
	/// What the character wears: the generated body texture (skin, dirt, blood, the garments without a mesh) and the garment, hair and beard meshes
	/// drawn with it; `None`: the plain body with its skin file.
	pub look: Option<Arc<CharacterLook>>,
}

impl Default for PlayedBody {
	fn default() -> PlayedBody {
		PlayedBody {
			sex: BodySex::Male,
			pose: None,
			angle: None,
			view_axis: None,
			aiming: false,
			aimed_firearm: false,
			hit_chance: None,
			look: None,
		}
	}
}

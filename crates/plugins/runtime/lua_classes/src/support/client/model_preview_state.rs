//! What a model preview element (`UI3DModel`) is told to show: the settings the Lua gives it. The picture is drawn by the 3D pass from them
//! (spec/ui/drawing.md D38, spec/render/animation-api.md AP15).

use std::collections::BTreeMap;

use pz_lua::Value;

/// The direction a preview shows its character facing until the Lua sets one.
pub const DEFAULT_DIRECTION: &str = "S";

/// Whose look a preview draws.
#[derive(Clone, Debug, Default)]
pub enum PreviewSubject {
	/// The survivor description the creation screens edit (`setSurvivorDesc`, and a preview nobody gave a subject).
	#[default]
	Description,
	/// A character of the game (`setCharacter`): the Lua object it was given.
	Character(Value),
}

#[derive(Clone, Debug)]
pub struct ModelPreviewState {
	pub subject: PreviewSubject,
	/// The compass direction the character faces, by name (`S`).
	pub direction: String,
	pub do_random_ext_animations: bool,
	pub animate: bool,
	pub isometric: bool,
	/// The animation state the preview's own animator is in (`idle`, `walk`, `run`).
	pub animation_state: String,
	pub anim_set_name: String,
	pub outfit_name: String,
	/// The animation variables the Lua set, by name, as text.
	pub variables: BTreeMap<String, String>,
	pub x_offset: f32,
	pub y_offset: f32,
	pub zoom: f32,
	/// Whether the Lua set its own vertical offset (the default offset is used otherwise).
	pub has_y_offset: bool,
	/// The pointer's travel along x since the left button went down on the preview or the last step it turned; none while the button is up.
	pub drag_travel: Option<f32>,
}

impl Default for ModelPreviewState {
	fn default() -> Self {
		ModelPreviewState {
			subject: PreviewSubject::Description,
			direction: DEFAULT_DIRECTION.to_owned(),
			do_random_ext_animations: false,
			animate: false,
			isometric: false,
			animation_state: String::new(),
			anim_set_name: String::new(),
			outfit_name: String::new(),
			variables: BTreeMap::new(),
			x_offset: 0.0,
			y_offset: 0.0,
			zoom: 0.0,
			has_y_offset: false,
			drag_travel: None,
		}
	}
}

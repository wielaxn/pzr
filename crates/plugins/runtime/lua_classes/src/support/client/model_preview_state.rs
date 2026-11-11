/// What a model preview element (`UI3DModel`) is told to show: the settings the Lua gives it. The drawing of the model is the 3D step's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModelPreviewState {
	pub direction: Option<String>,
	pub do_random_ext_animations: bool,
	pub isometric: bool,
	pub animation_state: String,
	pub has_survivor: bool,
	pub y_offset: f32,
	pub zoom: f32,
}

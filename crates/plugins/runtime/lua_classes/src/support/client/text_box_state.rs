use pz_ui::TextEditor;

/// What a text entry box (`UITextBox2`) holds that the Lua sets and reads: its text and its editing state, its switches and its placeholder
/// (spec/ui/input.md I23 to I27, widgets-java.md V10).
#[derive(Clone, Debug)]
pub struct TextBoxState {
	/// The text, the cursor, the selection and the limits.
	pub editor: TextEditor,
	pub placeholder: String,
	pub editable: bool,
	pub selectable: bool,
	pub clear_button: bool,
	pub masked: bool,
	/// Whether the box is in text-entry mode: it has the keyboard (I23).
	pub doing_entry: bool,
	/// The name of the font the box writes in (`UIFont.Small`).
	pub font: String,
	/// Whether the engine draws the box's frame (it does not until the Lua turns it on: the shipped text boxes draw their own).
	pub has_frame: bool,
	/// The colour of the text, red, green, blue and alpha.
	pub text_colour: [f32; 4],
	/// The colour of the placeholder text.
	pub placeholder_colour: [f32; 4],
	/// The time the cursor blink last restarted, in milliseconds.
	pub blink_started_ms: f64,
}

/// The font a box has until the Lua says another.
pub const DEFAULT_FONT: &str = "Small";
/// The colour of a box's text until the Lua sets one: white (spec/ui/fonts-and-text.md F27).
pub const DEFAULT_TEXT_COLOUR: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
/// The colour of the placeholder text until the Lua sets one: grey 0.5 (F27).
pub const DEFAULT_PLACEHOLDER_COLOUR: [f32; 4] = [0.5, 0.5, 0.5, 1.0];

impl Default for TextBoxState {
	/// A new box is empty, editable but not selectable, has no clear button and no length limit.
	fn default() -> Self {
		TextBoxState {
			editor: TextEditor::default(),
			placeholder: String::new(),
			editable: true,
			selectable: false,
			clear_button: false,
			masked: false,
			doing_entry: false,
			font: DEFAULT_FONT.to_owned(),
			has_frame: false,
			text_colour: DEFAULT_TEXT_COLOUR,
			placeholder_colour: DEFAULT_PLACEHOLDER_COLOUR,
			blink_started_ms: 0.0,
		}
	}
}

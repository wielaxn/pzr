/// An animation take of an FBX file.
#[derive(Debug, Clone, PartialEq)]
pub struct FbxAnimationStack {
	/// The take's name as the file writes it.
	pub name: String,
	/// The clip name the game makes from it: the text after the last `|`, trimmed (spec animation-clips AC4).
	pub clip_name: String,
	/// The first and last key time in seconds.
	pub seconds: (f64, f64),
}

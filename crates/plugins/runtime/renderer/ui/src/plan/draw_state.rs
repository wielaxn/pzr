/// The state the pixels of a quad are drawn under: whether the clip test is on and against which depth, and whether pixels of alpha 0 are dropped
/// (spec/ui/drawing.md D30, D32).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawState {
	/// The clip test is on: a pixel is drawn only where the stencil equals `reference`.
	pub clip_test: bool,
	pub reference: u8,
	/// Pixels whose final alpha is 0 are dropped.
	pub alpha_test: bool,
}

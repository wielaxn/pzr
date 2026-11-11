use super::clip_edit::ClipEdit;
use super::quad::Quad;

/// One entry of the frame's draw list.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DrawItem {
	Quad(Quad),
	Clip(ClipEdit),
}

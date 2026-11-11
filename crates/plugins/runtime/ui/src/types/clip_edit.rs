use super::pixel_rect::PixelRect;

/// A change of the clip (the stencil) the draw calls make; it applies to every later draw of the frame until it is undone (spec/ui/drawing.md D30).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClipEdit {
	/// `setStencilRect`: restricts drawing to the part of the rectangle inside the clip so far.
	Rectangle(PixelRect),
	/// `setStencilCircle`: the same with a stretched circle picture; the pixels of the box whose picture alpha is above 0 count as inside.
	Circle(PixelRect),
	/// `clearStencilRect`: removes the innermost clip.
	Clear,
	/// `suspendStencil`: the clip test and the alpha test go off, the depth stays.
	Suspend,
	/// `resumeStencil`: both go on again.
	Resume,
	/// `repaintStencilRect`: marks the rectangle again inside the current depth.
	Repaint(PixelRect),
}

use super::clip_edit::ClipEdit;
use super::draw_item::DrawItem;
use super::quad::Quad;

/// The draw list of one interface frame: what the Lua's draw calls turned into, in call order. The painter of the renderer turns it into
/// pixels; nothing is drawn at the time of a call (spec/ui/drawing.md "Behaviour", spec/ui/render-stage.md G9).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UiFrame {
	pub items: Vec<DrawItem>,
}

impl UiFrame {
	/// Appends a quad.
	pub fn push_quad(
		&mut self,
		quad: Quad,
	) {
		self.items.push(DrawItem::Quad(quad));
	}

	/// Appends a change of the clip.
	pub fn push_clip(
		&mut self,
		edit: ClipEdit,
	) {
		self.items.push(DrawItem::Clip(edit));
	}

	/// How many quads the list holds.
	pub fn quad_count(&self) -> usize {
		self.items.iter().filter(|item| matches!(item, DrawItem::Quad(_))).count()
	}

	/// Takes the list, leaving an empty one: the frame is handed to the painter and the next frame starts clean.
	pub fn take(&mut self) -> UiFrame {
		UiFrame {
			items: std::mem::take(&mut self.items),
		}
	}
}

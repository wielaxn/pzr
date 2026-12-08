use super::element_id::ElementId;

/// What the frame calls on an element's Lua table (spec/ui/element-tree.md T24). Each call does nothing when the element has no table or the
/// table has no such function; an error inside a callback is the host's to report, and the frame carries on.
pub trait ElementCallbacks {
	/// `update(table)`, the 10 Hz callback (T20).
	fn update(
		&self,
		id: ElementId,
	);

	/// `onResize(table, width, height)` with the element's current size (T8).
	fn on_resize(
		&self,
		id: ElementId,
		width: f32,
		height: f32,
	);

	/// `prerender(table)` (T23).
	fn prerender(
		&self,
		id: ElementId,
	);

	/// `render(table)` (T23).
	fn render(
		&self,
		id: ElementId,
	);

	/// The engine's own `update()` of an element that has one, which runs every frame whatever the tick flag says (T19 step 7).
	fn update_every_frame(
		&self,
		_id: ElementId,
	) {
	}

	/// The update of a text entry box, which runs in place of the generic element update: no `update` callback, no resize pass and no
	/// children (spec/ui/input.md I27).
	fn update_text_box(
		&self,
		_id: ElementId,
	) {
	}
}

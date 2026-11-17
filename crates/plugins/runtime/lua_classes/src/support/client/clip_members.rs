//! The clip (stencil) methods of an element and the outline switch (spec/ui/drawing.md D30; spec/ui/element-tree.md T25, T35).
//!
//! A call puts a [`ClipEdit`] into the frame's draw list, which the painter applies to the pixels, and keeps the nesting count the root render
//! resets at the start of a frame.

use pz_lua::{Exception, Return};
use pz_ui::logic::draw::cut::cut;
use pz_ui::{ClipEdit, PixelRect};

use super::ClientState;
use super::draw_arguments::{number, place_of};
use super::state_class::{Cx, StateClass, nothing};
use crate::support::params::{DOUBLE, class};

type Context<'a, 'b> = Cx<'a, 'b, ClientState>;

/// The rectangle of a clip call: relative to the element plus its absolute position, cut separately to whole pixels, without the element's
/// scroll (D30).
fn clip_rectangle(c: &Context<'_, '_>) -> Result<PixelRect, Exception> {
	let place = place_of(c)?;
	let (x, y) = place.without_scroll(number(c, 0), number(c, 1));
	Ok(PixelRect {
		x: cut(x),
		y: cut(y),
		width: cut(number(c, 2)),
		height: cut(number(c, 3)),
	})
}

fn push(
	c: &Context<'_, '_>,
	edit: ClipEdit,
) {
	c.state.frame.borrow_mut().push_clip(edit);
}

/// Adds the clip and outline methods to an element class.
pub fn with_clip_members(class_def: StateClass<ClientState>) -> StateClass<ClientState> {
	let rectangle = [DOUBLE, DOUBLE, DOUBLE, DOUBLE];
	class_def
		.method("setStencilRect", &rectangle, "void", |c| open_clip(c, ClipEdit::Rectangle))
		.method("setStencilCircle", &rectangle, "void", |c| open_clip(c, ClipEdit::Circle))
		.method("clearStencilRect", &[], "void", |c| {
			let level = c.state.clip_level.get();
			c.state.clip_level.set(level.saturating_sub(1));
			push(c, ClipEdit::Clear);
			nothing()
		})
		.method("repaintStencilRect", &rectangle, "void", |c| {
			let rectangle = clip_rectangle(c)?;
			push(c, ClipEdit::Repaint(rectangle));
			nothing()
		})
		.method("suspendStencil", &[], "void", |c| {
			c.state.clip_suspended.set(true);
			push(c, ClipEdit::Suspend);
			nothing()
		})
		.method("resumeStencil", &[], "void", |c| {
			c.state.clip_suspended.set(false);
			push(c, ClipEdit::Resume);
			nothing()
		})
		// pzr:dev D181 StartOutline and EndOutline only remember the state; no outline shader is painted
		.method(
			"StartOutline",
			&[class("Texture"), DOUBLE, DOUBLE, DOUBLE, DOUBLE, DOUBLE],
			"void",
			|c| {
				c.state.outline_started.set(true);
				nothing()
			},
		)
		.method("EndOutline", &[], "void", |c| {
			c.state.outline_started.set(false);
			nothing()
		})
}

fn open_clip(
	c: &Context<'_, '_>,
	edit: fn(PixelRect) -> ClipEdit,
) -> Result<Return, Exception> {
	let rectangle = clip_rectangle(c)?;
	c.state.clip_level.set(c.state.clip_level.get() + 1);
	push(c, edit(rectangle));
	nothing()
}

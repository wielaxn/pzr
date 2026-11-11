//! The Lua class `zombie.ui.UITextBox2`: the text entry box, an element with extra members. Besides the element members it holds its text, its
//! cursor and its switches. The editing, the focus and the keys are `support/client/text_entry.rs` (spec/ui/input.md I23 to I27); the drawing is
//! `support/client/text_box_draw.rs`.

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, ParamType, Return};
use pz_ui::ElementId;

use crate::support::client::element_members::with_element_members;
use crate::support::client::state_class::{Cx, StateClass, nothing, object};
use crate::support::client::text_box_state::TextBoxState;
use crate::support::client::text_entry;
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{BOOLEAN, DOUBLE, INT, TEXT};

pub const LONG_NAME: &str = "zombie.ui.UITextBox2";
const CLASS_NAME: &str = "UITextBox2";

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	let params = [ParamType::Class("UIFont".to_string()), INT, INT, INT, INT, TEXT, BOOLEAN];
	let class = with_element_members(
		StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME).parent("UIElement"),
	)
	.constructor(&params, |c| {
		let id = c.state.tree.borrow_mut().create(CLASS_NAME, None);
		let mut tree = c.state.tree.borrow_mut();
		if let Some(element) = tree.get_mut(id) {
			element.x = c.float(1) as f32;
			element.y = c.float(2) as f32;
			element.width = c.float(3) as f32;
			element.height = c.float(4) as f32;
		}
		drop(tree);
		text_entry::box_made(c.state, id);
		let font = c.constant_text(0);
		change_box(c, id, |b| {
			if let Some(font) = font {
				b.font = font;
			}
			b.editor.set_text(c.text(5).unwrap_or_default());
		});
		Ok(object(CLASS_NAME, u64::from(id.0)))
	});
	let class = text_members(class);
	let class = limit_members(class);
	let class = entry_members(class);
	look_members(class).build()
}

fn text_members(class: StateClass<ClientState>) -> StateClass<ClientState> {
	class
		.method("SetText", &[TEXT], "void", |c| {
			set(c, |b| b.editor.set_text(c.text(0).unwrap_or_default()))
		})
		.method("getText", &[], "String", |c| {
			Ok(Return::Text(get(c, |b| b.editor.text().to_owned())?))
		})
		.method("getInternalText", &[], "String", |c| {
			Ok(Return::Text(get(c, |b| b.editor.internal_text().to_owned())?))
		})
		.method("clearInput", &[], "void", |c| {
			text_entry::clear_input(c.state, c.lua(), this(c)?);
			nothing()
		})
		.method("setPlaceholderText", &[TEXT], "void", |c| {
			set(c, |b| b.placeholder = c.text(0).unwrap_or_default().to_owned())
		})
		.method("getPlaceholderText", &[], "String", |c| {
			Ok(Return::Text(get(c, |b| b.placeholder.clone())?))
		})
		.method("setMasked", &[BOOLEAN], "void", |c| set(c, |b| b.masked = c.bool(0)))
		.method("isMasked", &[], "boolean", |c| Ok(Return::Bool(get(c, |b| b.masked)?)))
		.method("getCursorPos", &[], "int", |c| {
			Ok(Return::Int(get(c, |b| b.editor.cursor() as i64)?))
		})
		.method("setCursorPos", &[INT], "void", |c| {
			set(c, |b| b.editor.set_cursor(c.int(0).max(0) as usize))
		})
		.method("selectAll", &[], "void", |c| set(c, |b| b.editor.select_all()))
}

fn limit_members(class: StateClass<ClientState>) -> StateClass<ClientState> {
	class
		.method("setMultipleLine", &[BOOLEAN], "void", |c| {
			set(c, |b| b.editor.multiple_line = c.bool(0))
		})
		.method("isMultipleLine", &[], "boolean", |c| {
			Ok(Return::Bool(get(c, |b| b.editor.multiple_line)?))
		})
		.method("setOnlyNumbers", &[BOOLEAN], "void", |c| {
			set(c, |b| b.editor.only_numbers = c.bool(0))
		})
		.method("isOnlyNumbers", &[], "boolean", |c| {
			Ok(Return::Bool(get(c, |b| b.editor.only_numbers)?))
		})
		.method("setOnlyText", &[BOOLEAN], "void", |c| set(c, |b| b.editor.only_text = c.bool(0)))
		.method("isOnlyText", &[], "boolean", |c| Ok(Return::Bool(get(c, |b| b.editor.only_text)?)))
		.method("setMaxLines", &[INT], "void", |c| set(c, |b| b.editor.max_lines = c.int(0) as i32))
		.method("getMaxLines", &[], "int", |c| {
			Ok(Return::Int(i64::from(get(c, |b| b.editor.max_lines)?)))
		})
		.method("setMaxTextLength", &[INT], "void", |c| {
			set(c, |b| b.editor.max_text_length = c.int(0) as i32)
		})
		.method("getMaxTextLength", &[], "int", |c| {
			Ok(Return::Int(i64::from(get(c, |b| b.editor.max_text_length)?)))
		})
		.method("setForceUpperCase", &[BOOLEAN], "void", |c| {
			set(c, |b| b.editor.force_upper_case = c.bool(0))
		})
		.method("getForceUpperCase", &[], "boolean", |c| {
			Ok(Return::Bool(get(c, |b| b.editor.force_upper_case)?))
		})
}

fn entry_members(class: StateClass<ClientState>) -> StateClass<ClientState> {
	class
		.method("setEditable", &[BOOLEAN], "void", |c| set(c, |b| b.editable = c.bool(0)))
		.method("isEditable", &[], "boolean", |c| Ok(Return::Bool(get(c, |b| b.editable)?)))
		.method("setSelectable", &[BOOLEAN], "void", |c| set(c, |b| b.selectable = c.bool(0)))
		.method("isSelectable", &[], "boolean", |c| Ok(Return::Bool(get(c, |b| b.selectable)?)))
		.method("setClearButton", &[BOOLEAN], "void", |c| set(c, |b| b.clear_button = c.bool(0)))
		.method("hasClearButton", &[], "boolean", |c| Ok(Return::Bool(get(c, |b| b.clear_button)?)))
		.method("focus", &[], "void", |c| {
			text_entry::focus(c.state, c.lua(), this(c)?);
			nothing()
		})
		.method("unfocus", &[], "void", |c| {
			text_entry::unfocus(c.state, c.lua(), this(c)?);
			nothing()
		})
		.method("isFocused", &[], "boolean", |c| Ok(Return::Bool(get(c, |b| b.doing_entry)?)))
		.method("isDoingTextEntry", &[], "boolean", |c| {
			Ok(Return::Bool(get(c, |b| b.doing_entry)?))
		})
		.method("setDoingTextEntry", &[BOOLEAN], "void", |c| set(c, |b| b.doing_entry = c.bool(0)))
		.method("ignoreFirstInput", &[], "void", |c| set(c, |b| b.editor.ignore_first = true))
		.method("isIgnoreFirst", &[], "boolean", |c| {
			Ok(Return::Bool(get(c, |b| b.editor.ignore_first)?))
		})
		.method("setIgnoreFirst", &[BOOLEAN], "void", |c| {
			set(c, |b| b.editor.ignore_first = c.bool(0))
		})
}

fn look_members(class: StateClass<ClientState>) -> StateClass<ClientState> {
	class
		.method("setHasFrame", &[BOOLEAN], "void", |c| set(c, |b| b.has_frame = c.bool(0)))
		.method("getHasFrame", &[], "boolean", |c| Ok(Return::Bool(get(c, |b| b.has_frame)?)))
		.method("setFont", &[ParamType::Class("UIFont".to_string())], "void", |c| {
			let font = c.constant_text(0);
			set(c, |b| {
				if let Some(font) = font {
					b.font = font;
				}
			})
		})
		.method("setTextRGBA", &[DOUBLE, DOUBLE, DOUBLE, DOUBLE], "void", |c| {
			set(c, |b| b.text_colour = channels(c))
		})
		.method("setPlaceholderTextRGBA", &[DOUBLE, DOUBLE, DOUBLE, DOUBLE], "void", |c| {
			set(c, |b| b.placeholder_colour = channels(c))
		})
}

fn channels(c: &Cx<'_, '_, ClientState>) -> [f32; 4] {
	[c.float32(0), c.float32(1), c.float32(2), c.float32(3)]
}

fn this(c: &Cx<'_, '_, ClientState>) -> Result<ElementId, Exception> {
	Ok(ElementId(c.this_raw()? as u32))
}

/// Changes the state of the box the method was called on.
fn set(
	c: &Cx<'_, '_, ClientState>,
	change: impl FnOnce(&mut TextBoxState),
) -> Result<Return, Exception> {
	change_box(c, this(c)?, change);
	nothing()
}

fn change_box(
	c: &Cx<'_, '_, ClientState>,
	id: ElementId,
	change: impl FnOnce(&mut TextBoxState),
) {
	change(c.state.text_boxes.borrow_mut().entry(id).or_default());
}

/// Reads the state of the box the method was called on (a box nobody set has the defaults).
fn get<R>(
	c: &Cx<'_, '_, ClientState>,
	read: impl FnOnce(&TextBoxState) -> R,
) -> Result<R, Exception> {
	let boxes = c.state.text_boxes.borrow();
	Ok(match boxes.get(&this(c)?) {
		Some(state) => read(state),
		None => read(&TextBoxState::default()),
	})
}

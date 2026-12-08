//! The calls the frame makes on an element's Lua table: `update`, `onResize`, `prerender`, `render`, `onScrollPosChanged`
//! (spec/ui/element-tree.md T3, T6, T8, T20, T23, T24).
//!
//! The name is looked up like a normal field read, so a method of the shipped Lua class is found too (T3). The call is protected: an error is
//! kept in the client's list of callback errors and the frame goes on.

use std::cell::RefCell;

use pz_lua::{Function, Lua, Value};
use pz_ui::{CallbackResult, ElementCallbacks, ElementId, InputCallbacks};

use super::ClientState;
use super::clip_mark::ClipMark;
use super::model_drag;
use super::model_draw::{self, MODEL_PREVIEW_CLASS};
use super::moodle_panel_draw;
use super::moodle_panel_update;
use super::text_box_draw;
use super::text_entry::{self, TEXT_BOX_CLASS};

/// The class name of the engine's moodle panel, which draws itself.
const MOODLE_PANEL_CLASS: &str = "MoodlesUI";

/// The Lua table of an element, and the engine calls made on it, over one client state and its VM.
pub struct LuaElementCallbacks<'a> {
	state: &'a ClientState,
	lua: &'a Lua,
	/// The elements whose `prerender` has run and whose `render` has not: where the clip stood when each began and whether its drawing has failed.
	drawing: RefCell<Vec<ClipMark>>,
}

impl<'a> LuaElementCallbacks<'a> {
	pub fn new(
		state: &'a ClientState,
		lua: &'a Lua,
	) -> LuaElementCallbacks<'a> {
		LuaElementCallbacks {
			state,
			lua,
			drawing: RefCell::new(Vec::new()),
		}
	}

	/// Calls `name(table, arguments...)` on the element's table when the element has a table that has such a function.
	pub fn call(
		&self,
		id: ElementId,
		name: &str,
		arguments: &[Value],
	) {
		self.call_and_say_if_it_raised(id, name, arguments);
	}

	/// The same call, and whether it raised an error (kept in the client's list of callback errors).
	fn call_and_say_if_it_raised(
		&self,
		id: ElementId,
		name: &str,
		arguments: &[Value],
	) -> bool {
		let Some(table) = self.table_of(id) else {
			return false;
		};
		let function = match table.get_str(name) {
			Ok(Value::Function(function)) => function,
			Ok(_) => return false,
			Err(why) => {
				self.keep_error(name, &why.to_string());
				return true;
			}
		};
		self.run(&function, Value::Table(table), arguments, name)
	}

	/// Calls `name(table, arguments...)` and says what it answered (spec/ui/input.md I9).
	fn answer(
		&self,
		id: ElementId,
		name: &str,
		arguments: &[Value],
	) -> CallbackResult {
		let Some(table) = self.table_of(id) else {
			return CallbackResult::Missing;
		};
		let function = match table.get_str(name) {
			Ok(Value::Function(function)) => function,
			Ok(_) => return CallbackResult::Missing,
			Err(why) => {
				self.keep_error(name, &why.to_string());
				return CallbackResult::Missing;
			}
		};
		let mut all = vec![Value::Table(table)];
		all.extend_from_slice(arguments);
		match function.call(&all) {
			Ok(results) => match results.first() {
				Some(Value::Bool(answer)) => CallbackResult::Answer(*answer),
				_ => CallbackResult::Nothing,
			},
			Err(why) => {
				self.keep_error(name, &why.to_string());
				CallbackResult::Nothing
			}
		}
	}

	fn table_has(
		&self,
		id: ElementId,
		name: &str,
	) -> bool {
		self.table_of(id).is_some_and(|table| matches!(table.get_str(name), Ok(Value::Function(_))))
	}

	/// Whether the element is a model preview and the callback is one it takes part in, turning its character under a drag.
	fn drags_itself(
		&self,
		id: ElementId,
		name: &str,
	) -> bool {
		self.is_model_preview(id) && model_drag::is_drag_callback(name)
	}

	fn is_model_preview(
		&self,
		id: ElementId,
	) -> bool {
		self.state.tree.borrow().get(id).is_some_and(|e| e.class_name == MODEL_PREVIEW_CLASS)
	}

	fn is_moodle_panel(
		&self,
		id: ElementId,
	) -> bool {
		self.state.tree.borrow().get(id).is_some_and(|e| e.class_name == MOODLE_PANEL_CLASS)
	}

	fn is_text_box(
		&self,
		id: ElementId,
	) -> bool {
		self.state.tree.borrow().get(id).is_some_and(|e| e.class_name == TEXT_BOX_CLASS)
	}

	fn table_of(
		&self,
		id: ElementId,
	) -> Option<pz_lua::Table> {
		let slot = self.state.tree.borrow().get(id)?.table_slot?;
		self.state.element_tables.borrow().get(slot).cloned()
	}

	fn run(
		&self,
		function: &Function,
		table: Value,
		arguments: &[Value],
		name: &str,
	) -> bool {
		let mut all = vec![table];
		all.extend_from_slice(arguments);
		match function.call(&all) {
			Ok(_) => false,
			Err(why) => {
				self.keep_error(name, &why.to_string());
				true
			}
		}
	}

	fn keep_error(
		&self,
		name: &str,
		message: &str,
	) {
		self.state.callback_errors.borrow_mut().push(format!("{name}: {message}"));
	}

	/// The element's drawing is over (its `render` ran): when a call of it failed and the switch is on, the clips it opened and left open are closed
	/// (registry row Q345; the original leaves them on for the rest of the frame).
	fn end_drawing(
		&self,
		id: ElementId,
		render_raised: bool,
	) {
		let mark = {
			let mut drawing = self.drawing.borrow_mut();
			match drawing.last() {
				Some(last) if last.element == id => drawing.pop(),
				_ => None,
			}
		};
		let Some(mark) = mark else {
			return;
		};
		// pzr:fix Q345 a failed prerender or render has the clips it left open closed when the element's drawing ends, so the rest of the interface still draws
		if (mark.failed || render_raised) && self.state.close_failed_clips.get() {
			mark.close_what_is_left_open(self.state);
		}
	}

	/// The VM the calls go to.
	pub fn lua(&self) -> &Lua {
		self.lua
	}
}

impl ElementCallbacks for LuaElementCallbacks<'_> {
	fn update(
		&self,
		id: ElementId,
	) {
		self.call(id, "update", &[]);
	}

	fn update_every_frame(
		&self,
		id: ElementId,
	) {
		if self.is_moodle_panel(id) {
			moodle_panel_update::update(self.state, id);
		}
	}

	fn on_resize(
		&self,
		id: ElementId,
		width: f32,
		height: f32,
	) {
		let size = [Value::Number(f64::from(width)), Value::Number(f64::from(height))];
		self.call(id, "onResize", &size);
	}

	fn prerender(
		&self,
		id: ElementId,
	) {
		let mut mark = ClipMark::here(self.state, id);
		mark.failed = self.call_and_say_if_it_raised(id, "prerender", &[]);
		self.drawing.borrow_mut().push(mark);
	}

	fn render(
		&self,
		id: ElementId,
	) {
		let raised = self.call_and_say_if_it_raised(id, "render", &[]);
		self.end_drawing(id, raised);
		if self.is_text_box(id) {
			text_box_draw::draw(self.state, id);
		}
		if self.is_model_preview(id) {
			model_draw::draw(self.state, id);
		}
		if self.is_moodle_panel(id) {
			moodle_panel_draw::draw(self.state, id);
		}
	}

	fn update_text_box(
		&self,
		id: ElementId,
	) {
		text_entry::update(self.state, id);
	}
}

impl InputCallbacks for LuaElementCallbacks<'_> {
	fn has(
		&self,
		id: ElementId,
		name: &str,
	) -> bool {
		self.table_has(id, name) || self.drags_itself(id, name)
	}

	fn call(
		&self,
		id: ElementId,
		name: &str,
		arguments: &[f64],
	) -> CallbackResult {
		let values: Vec<Value> = arguments.iter().map(|n| Value::Number(*n)).collect();
		if !self.drags_itself(id, name) {
			return self.answer(id, name, &values);
		}
		// the preview turns its character itself, besides what its table's callback does
		let consumed = model_drag::handle(self.state, id, name, arguments);
		match self.answer(id, name, &values) {
			CallbackResult::Answer(answer) => CallbackResult::Answer(answer || consumed),
			_ if consumed => CallbackResult::Answer(true),
			other => other,
		}
	}

	fn replaced_left_down(
		&self,
		id: ElementId,
		x: f32,
		y: f32,
	) -> Option<bool> {
		self.is_text_box(id).then(|| text_entry::press(self.state, self.lua, id, (x, y)))
	}

	fn always_consumes_left_up(
		&self,
		id: ElementId,
	) -> bool {
		self.is_text_box(id)
	}
}

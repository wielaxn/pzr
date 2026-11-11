//! The text box that has the keyboard: focus, clicks, the queue of key presses and the box's own update (spec/ui/input.md I23 to I27).
//!
//! The editing rules are `pz-ui`'s (`TextEditor`); this file ties them to the Lua tables of the boxes and to the keys the frame sampled.

use pz_lua::{Lua, Value};
use pz_ui::logic::draw::text_measure::measure_width;
use pz_ui::logic::input::key_codes::{CONTROL_KEYS, KEY_ESCAPE, SHIFT_KEYS};
use pz_ui::{ElementId, Modifiers, TextCallback};

use super::ClientState;
use super::lua_callbacks::LuaElementCallbacks;

/// The class name of the text entry box.
pub const TEXT_BOX_CLASS: &str = "UITextBox2";
/// The part of an element's name that keeps a text box focused when the mouse goes down somewhere else (I23).
const CHAT_ENTRY_NAME: &str = "chat text entry";
/// The Lua event the Tab key fires in a box.
pub const SWITCH_CHAT_STREAM: &str = "SwitchChatStream";
/// The width of the clear button's margin: it sits in the rightmost `4 + clear button size` pixels inside the inset (I24).
const CLEAR_BUTTON_MARGIN: f32 = 4.0;

/// A text box was made: it is now the global active text entry, though it is not in text-entry mode until clicked or focused (I23).
pub fn box_made(
	state: &ClientState,
	id: ElementId,
) {
	state.text_boxes.borrow_mut().entry(id).or_default();
	state.input.active_text_entry.set(Some(id));
}

/// Gives the box the keyboard (`focus()` or a click): it enters text-entry mode and becomes the active text entry. A box that was in text-entry mode
/// before stays in it (the stock's picture of two focused boxes shows both with a cursor); the press that clicked this box already ended the
/// active box's entry ([`let_go_at_press`]).
pub fn focus(
	state: &ClientState,
	_lua: &Lua,
	id: ElementId,
) {
	let mut boxes = state.text_boxes.borrow_mut();
	let entry = boxes.entry(id).or_default();
	entry.doing_entry = true;
	entry.blink_started_ms = state.now_ms.get();
	drop(boxes);
	state.input.active_text_entry.set(Some(id));
}

/// Ends the box's text entry and calls `onLostFocus` (`unfocus()`).
pub fn unfocus(
	state: &ClientState,
	lua: &Lua,
	id: ElementId,
) {
	lose_focus(state, lua, id);
	if state.input.active_text_entry.get() == Some(id) {
		state.input.active_text_entry.set(None);
	}
}

fn lose_focus(
	state: &ClientState,
	lua: &Lua,
	id: ElementId,
) {
	if let Some(entry) = state.text_boxes.borrow_mut().get_mut(&id) {
		entry.doing_entry = false;
	}
	LuaElementCallbacks::new(state, lua).call(id, "onLostFocus", &[]);
}

/// The left button went down somewhere: the active text entry ends before anything is routed, unless its name says it is the chat's (I23).
pub fn let_go_at_press(
	state: &ClientState,
	lua: &Lua,
) {
	let Some(active) = state.input.active_text_entry.get() else {
		return;
	};
	let keeps_focus = state
		.tree
		.borrow()
		.get(active)
		.is_some_and(|element| element.name.contains(CHAT_ENTRY_NAME));
	if !keeps_focus {
		unfocus(state, lua, active);
	}
}

/// The left press on a text box, which replaces the generic routine (I24): true when the press was consumed.
pub fn press(
	state: &ClientState,
	lua: &Lua,
	id: ElementId,
	point: (f32, f32),
) -> bool {
	if !state.tree.borrow().get(id).is_some_and(|element| element.visible) {
		return false;
	}
	if clear_button_hit(state, id, point.0) {
		clear_input(state, lua, id);
		return true;
	}
	let (editable, selectable) =
		state.text_boxes.borrow().get(&id).map_or((true, false), |b| (b.editable, b.selectable));
	if !editable && !selectable {
		if let Some(entry) = state.text_boxes.borrow_mut().get_mut(&id) {
			entry.doing_entry = false;
		}
		return false;
	}
	focus(state, lua, id);
	let at = cursor_at_pixel(state, id, point.0);
	if let Some(entry) = state.text_boxes.borrow_mut().get_mut(&id) {
		entry.editor.set_cursor(at);
	}
	true
}

/// Whether a click at `x` (relative to the box) is on the clear button: it is enabled, the text is not empty and the click is in the rightmost
/// part of the box (I24).
fn clear_button_hit(
	state: &ClientState,
	id: ElementId,
	x: f32,
) -> bool {
	let boxes = state.text_boxes.borrow();
	let Some(entry) = boxes.get(&id) else {
		return false;
	};
	if !entry.clear_button || entry.editor.internal_text().is_empty() {
		return false;
	}
	let width = state.tree.borrow().get(id).map_or(0.0, |e| e.width);
	let size = font_line_height(state, &entry.font) as f32 - CLEAR_BUTTON_MARGIN;
	x >= width - inset(entry.has_frame) - CLEAR_BUTTON_MARGIN - size
}

/// `clearInput`: empties the text and tells the table the text changed.
pub fn clear_input(
	state: &ClientState,
	lua: &Lua,
	id: ElementId,
) {
	if let Some(entry) = state.text_boxes.borrow_mut().get_mut(&id) {
		entry.editor.set_text("");
		entry.editor.update();
	}
	LuaElementCallbacks::new(state, lua).call(id, "onTextChange", &[]);
}

/// The inset of the box's text from its edge: 5 pixels with a frame, 2 without (spec/ui/fonts-and-text.md F26).
pub fn inset(has_frame: bool) -> f32 {
	if has_frame {
		5.0
	} else {
		2.0
	}
}

fn font_line_height(
	state: &ClientState,
	font: &str,
) -> i32 {
	state.fonts.borrow().font(font).map_or(0, |f| f.font.line_height())
}

/// The character offset a pixel column inside the box is nearest to: the cursor goes where a click lands (I24).
pub fn cursor_at_pixel(
	state: &ClientState,
	id: ElementId,
	x: f32,
) -> usize {
	let boxes = state.text_boxes.borrow();
	let Some(entry) = boxes.get(&id) else {
		return 0;
	};
	let Some(font) = state.fonts.borrow().font(&entry.font) else {
		return 0;
	};
	let target = x - inset(entry.has_frame);
	let text = entry.editor.internal_text();
	let mut best = 0;
	let mut previous_width = 0;
	for (count, (byte, _)) in text.char_indices().map(|(b, c)| (b + c.len_utf8(), c)).enumerate() {
		let width = measure_width(&font, &text[..byte]);
		if target < (previous_width + width) as f32 / 2.0 {
			return best;
		}
		best = count + 1;
		previous_width = width;
	}
	best
}

/// The box's own update, which runs in place of the generic element update (I26, I27).
pub fn update(
	state: &ClientState,
	id: ElementId,
) {
	if let Some(entry) = state.text_boxes.borrow_mut().get_mut(&id) {
		entry.editor.update();
	}
}

/// What the queue of key presses asks the host to do beyond the box.
#[derive(Default)]
pub struct QueueEffects {
	/// The Lua events to fire.
	pub events: Vec<&'static str>,
}

/// The key presses and characters of this frame go to the box that has the keyboard, in the frame step after the drawing (I25). Without such a
/// box the queue is thrown away.
pub fn process_queue(
	state: &ClientState,
	lua: &Lua,
) -> QueueEffects {
	let queue = std::mem::take(&mut *state.input.text_queue.borrow_mut());
	let mut effects = QueueEffects::default();
	let Some(id) = active_box_taking_keys(state) else {
		return effects;
	};
	for event in queue {
		let told = type_into(state, id, event);
		for callback in told {
			tell(state, lua, id, callback, &mut effects);
		}
	}
	if let Some(entry) = state.text_boxes.borrow_mut().get_mut(&id) {
		entry.editor.end_of_queue();
	}
	effects
}

fn active_box_taking_keys(state: &ClientState) -> Option<ElementId> {
	let id = state.input.active_text_entry.get()?;
	let boxes = state.text_boxes.borrow();
	let entry = boxes.get(&id)?;
	(entry.doing_entry && entry.editable).then_some(id)
}

fn type_into(
	state: &ClientState,
	id: ElementId,
	event: pz_ui::TextEntryEvent,
) -> Vec<TextCallback> {
	let keyboard = state.input.keyboard.borrow();
	let modifiers = Modifiers {
		shift: SHIFT_KEYS.iter().any(|&code| keyboard.is_down_raw(code)),
		control: CONTROL_KEYS.iter().any(|&code| keyboard.is_down_raw(code)),
	};
	drop(keyboard);
	let mut boxes = state.text_boxes.borrow_mut();
	let Some(entry) = boxes.get_mut(&id) else {
		return Vec::new();
	};
	let before = entry.editor.internal_text().to_owned();
	let told = entry.editor.handle(event, modifiers, &mut state.input.clipboard.borrow_mut());
	if entry.editor.internal_text() != before {
		entry.blink_started_ms = state.now_ms.get();
	}
	told
}

fn tell(
	state: &ClientState,
	lua: &Lua,
	id: ElementId,
	callback: TextCallback,
	effects: &mut QueueEffects,
) {
	let calls = LuaElementCallbacks::new(state, lua);
	match callback {
		TextCallback::TextChanged => calls.call(id, "onTextChange", &[]),
		TextCallback::CommandEntered => calls.call(id, "onCommandEntered", &[]),
		TextCallback::OtherKey(code) => {
			if code == KEY_ESCAPE {
				state.input.keyboard.borrow_mut().eat(KEY_ESCAPE);
			}
			calls.call(id, "onOtherKey", &[Value::Number(f64::from(code))]);
		}
		TextCallback::PressedUp => calls.call(id, "onPressUp", &[]),
		TextCallback::PressedDown => calls.call(id, "onPressDown", &[]),
		TextCallback::SwitchChatStream => effects.events.push(SWITCH_CHAT_STREAM),
	}
}

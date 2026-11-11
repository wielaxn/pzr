//! The editing of a text box (spec/ui/input.md I24 to I27): the text, the cursor and the selection, and what each key does to them.

use super::key_codes::{
	ALT_KEYS, CONTROL_KEYS, KEY_A, KEY_BACKSPACE, KEY_C, KEY_CAPS_LOCK, KEY_DELETE, KEY_DOWN,
	KEY_END, KEY_ENTER, KEY_ESCAPE, KEY_HOME, KEY_LEFT, KEY_NUMPAD_ENTER, KEY_RIGHT, KEY_TAB,
	KEY_UP, KEY_V, KEY_X, SHIFT_KEYS, is_function_key,
};
use crate::types::text_entry_event::TextEntryEvent;

/// The most characters typing puts in a box (the limit the Lua sets with `setMaxTextLength` is separate and cuts the text at the next update).
pub const TYPING_LIMIT: usize = 2000;
/// The length limit a box has until the Lua sets one: none (I26).
pub const NO_LENGTH_LIMIT: i32 = -1;
/// The number of lines a box takes until the Lua sets another (I26).
pub const DEFAULT_MAX_LINES: i32 = 1;

/// What the editing asks the host to tell the box's Lua table (I27).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextCallback {
	/// The text changed: `onTextChange`.
	TextChanged,
	/// Enter in a single-line box: `onCommandEntered`.
	CommandEntered,
	/// A key the box does not use: `onOtherKey(code)`. Escape's release is eaten too.
	OtherKey(u16),
	/// Up or down in the box: `onPressUp`, `onPressDown`.
	PressedUp,
	PressedDown,
	/// Tab also fires the event `SwitchChatStream`.
	SwitchChatStream,
}

/// Which modifier keys are held while a key is handled.
#[derive(Clone, Copy, Debug, Default)]
pub struct Modifiers {
	pub shift: bool,
	pub control: bool,
}

/// The text of a box and the editing state around it.
#[derive(Clone, Debug)]
pub struct TextEditor {
	/// What `getText` answers: the text as of the last update.
	text: String,
	/// The text being edited; it reaches `text` at the next update (I26).
	internal: String,
	cursor: usize,
	anchor: usize,
	pub max_text_length: i32,
	pub force_upper_case: bool,
	pub only_numbers: bool,
	pub only_text: bool,
	pub multiple_line: bool,
	pub max_lines: i32,
	/// Set by `ignoreFirstInput`: the characters of the rest of this frame's queue are dropped.
	pub ignore_first: bool,
	/// A request to set the cursor blink back to on: the text changed.
	pub blink_restarted: bool,
}

impl Default for TextEditor {
	fn default() -> Self {
		TextEditor {
			text: String::new(),
			internal: String::new(),
			cursor: 0,
			anchor: 0,
			max_text_length: NO_LENGTH_LIMIT,
			force_upper_case: false,
			only_numbers: false,
			only_text: false,
			multiple_line: false,
			max_lines: DEFAULT_MAX_LINES,
			ignore_first: false,
			blink_restarted: false,
		}
	}
}

impl TextEditor {
	/// The text as of the last update.
	pub fn text(&self) -> &str {
		&self.text
	}

	/// The text being edited.
	pub fn internal_text(&self) -> &str {
		&self.internal
	}

	/// Replaces the text (`SetText`): the cursor goes to the end.
	pub fn set_text(
		&mut self,
		text: &str,
	) {
		self.text = text.to_owned();
		self.internal = text.to_owned();
		self.cursor = self.internal.chars().count();
		self.anchor = self.cursor;
	}

	/// The box's own update: the length limit cuts the text, the upper-case switch upper-cases it, and the edited text becomes the text (I26).
	pub fn update(&mut self) {
		if self.max_text_length >= 0 {
			self.internal = self.internal.chars().take(self.max_text_length as usize).collect();
		}
		if self.force_upper_case {
			self.internal = self.internal.to_uppercase();
		}
		self.text = self.internal.clone();
		self.cursor = self.cursor.min(self.length());
		self.anchor = self.anchor.min(self.length());
	}

	pub fn length(&self) -> usize {
		self.internal.chars().count()
	}

	pub fn cursor(&self) -> usize {
		self.cursor
	}

	/// Puts the cursor at a character offset and drops the selection.
	pub fn set_cursor(
		&mut self,
		at: usize,
	) {
		self.cursor = at.min(self.length());
		self.anchor = self.cursor;
	}

	/// Moves the cursor, keeping the selection's anchor where it was.
	pub fn extend_selection_to(
		&mut self,
		at: usize,
	) {
		self.cursor = at.min(self.length());
	}

	/// Selects everything.
	pub fn select_all(&mut self) {
		self.anchor = 0;
		self.cursor = self.length();
	}

	/// The selected range as character offsets, or none when nothing is selected.
	pub fn selection(&self) -> Option<(usize, usize)> {
		(self.cursor != self.anchor)
			.then(|| (self.cursor.min(self.anchor), self.cursor.max(self.anchor)))
	}

	/// The selected text.
	pub fn selected_text(&self) -> String {
		self.selection()
			.map(|(from, to)| self.internal.chars().skip(from).take(to - from).collect())
			.unwrap_or_default()
	}

	/// Handles one queued key press of a box in text-entry mode and says what to tell the Lua (I25). `clipboard` is read by paste and written by
	/// cut and copy.
	pub fn handle(
		&mut self,
		event: TextEntryEvent,
		modifiers: Modifiers,
		clipboard: &mut String,
	) -> Vec<TextCallback> {
		let mut told = Vec::new();
		match event.code {
			KEY_ENTER | KEY_NUMPAD_ENTER => self.enter(&mut told),
			KEY_ESCAPE => told.push(TextCallback::OtherKey(KEY_ESCAPE)),
			KEY_TAB => {
				told.push(TextCallback::OtherKey(KEY_TAB));
				told.push(TextCallback::SwitchChatStream);
			}
			KEY_HOME => self.move_cursor(self.line_start(self.cursor), modifiers),
			KEY_END => self.move_cursor(self.line_end(self.cursor), modifiers),
			KEY_UP => self.vertical(-1, modifiers, TextCallback::PressedUp, &mut told),
			KEY_DOWN => self.vertical(1, modifiers, TextCallback::PressedDown, &mut told),
			KEY_LEFT => self.move_cursor(self.cursor.saturating_sub(1), modifiers),
			KEY_RIGHT => self.move_cursor(self.cursor + 1, modifiers),
			KEY_DELETE => self.delete(1, &mut told),
			KEY_BACKSPACE => self.delete(-1, &mut told),
			code if is_ignored_key(code) => {}
			code if modifiers.control && is_clipboard_key(code) => {
				self.clipboard_key(code, clipboard, &mut told)
			}
			_ => self.type_character(event, &mut told),
		}
		told
	}

	fn enter(
		&mut self,
		told: &mut Vec<TextCallback>,
	) {
		if !self.multiple_line {
			told.push(TextCallback::CommandEntered);
			return;
		}
		let lines = self.internal.split('\n').count() as i32;
		if lines < self.max_lines {
			self.insert("\n", told);
		}
	}

	fn type_character(
		&mut self,
		event: TextEntryEvent,
		told: &mut Vec<TextCallback>,
	) {
		let Some(character) = event.character.filter(|c| *c != '\0') else {
			return;
		};
		if self.ignore_first || self.length() >= TYPING_LIMIT || !self.accepts(character) {
			return;
		}
		self.insert(&character.to_string(), told);
	}

	/// The filters of the typed character: digits, `.` and `-` only, or ASCII letters only (I25).
	fn accepts(
		&self,
		character: char,
	) -> bool {
		if self.only_numbers {
			return character.is_ascii_digit() || character == '.' || character == '-';
		}
		if self.only_text {
			return character.is_ascii_alphabetic();
		}
		true
	}

	/// Ends the frame's queue: the "ignore first" flag stays on for the rest of the queue and is then cleared.
	pub fn end_of_queue(&mut self) {
		self.ignore_first = false;
	}

	/// Inserts text where the cursor is, replacing the selection; the cursor and the anchor sit after it.
	pub fn insert(
		&mut self,
		piece: &str,
		told: &mut Vec<TextCallback>,
	) {
		let (from, to) = self.selection().unwrap_or((self.cursor, self.cursor));
		let mut chars: Vec<char> = self.internal.chars().collect();
		let inserted: Vec<char> = piece.chars().collect();
		chars.splice(from..to, inserted.iter().copied());
		self.internal = chars.into_iter().collect();
		self.cursor = from + inserted.len();
		self.anchor = self.cursor;
		self.changed(told);
	}

	fn changed(
		&mut self,
		told: &mut Vec<TextCallback>,
	) {
		self.blink_restarted = true;
		told.push(TextCallback::TextChanged);
	}

	/// Backspace (`-1`) or Delete (`1`): removes the selection, or the character before or after the cursor.
	fn delete(
		&mut self,
		direction: i32,
		told: &mut Vec<TextCallback>,
	) {
		let (from, to) = match self.selection() {
			Some(range) => range,
			None if direction < 0 && self.cursor > 0 => (self.cursor - 1, self.cursor),
			None if direction > 0 && self.cursor < self.length() => (self.cursor, self.cursor + 1),
			None => return,
		};
		let mut chars: Vec<char> = self.internal.chars().collect();
		chars.drain(from..to);
		self.internal = chars.into_iter().collect();
		self.cursor = from;
		self.anchor = from;
		self.changed(told);
	}

	fn move_cursor(
		&mut self,
		to: usize,
		modifiers: Modifiers,
	) {
		self.cursor = to.min(self.length());
		if !modifiers.shift {
			self.anchor = self.cursor;
		}
	}

	/// Up (`-1`) or down (`1`): the cursor goes to the same column of the neighbouring line when there is one; the callback is told either way.
	fn vertical(
		&mut self,
		direction: i32,
		modifiers: Modifiers,
		callback: TextCallback,
		told: &mut Vec<TextCallback>,
	) {
		let column = self.cursor - self.line_start(self.cursor);
		let target = if direction < 0 {
			self.previous_line_position(column)
		} else {
			self.next_line_position(column)
		};
		if let Some(at) = target {
			self.move_cursor(at, modifiers);
		}
		told.push(callback);
	}

	fn line_start(
		&self,
		at: usize,
	) -> usize {
		let chars: Vec<char> = self.internal.chars().collect();
		chars[..at.min(chars.len())].iter().rposition(|c| *c == '\n').map_or(0, |p| p + 1)
	}

	fn line_end(
		&self,
		at: usize,
	) -> usize {
		let chars: Vec<char> = self.internal.chars().collect();
		chars.iter().skip(at).position(|c| *c == '\n').map_or(chars.len(), |p| at + p)
	}

	fn previous_line_position(
		&self,
		column: usize,
	) -> Option<usize> {
		let start = self.line_start(self.cursor);
		if start == 0 {
			return None;
		}
		let previous_start = self.line_start(start - 1);
		Some((previous_start + column).min(start - 1))
	}

	fn next_line_position(
		&self,
		column: usize,
	) -> Option<usize> {
		let end = self.line_end(self.cursor);
		if end >= self.length() {
			return None;
		}
		let next_start = end + 1;
		Some((next_start + column).min(self.line_end(next_start)))
	}

	fn clipboard_key(
		&mut self,
		code: u16,
		clipboard: &mut String,
		told: &mut Vec<TextCallback>,
	) {
		match code {
			KEY_A => self.select_all(),
			KEY_C => *clipboard = self.selected_text(),
			KEY_X => {
				*clipboard = self.selected_text();
				self.remove_selection();
			}
			KEY_V => {
				let pasted = clipboard.clone();
				self.insert(&pasted, told);
			}
			_ => {}
		}
	}

	fn remove_selection(&mut self) {
		let Some((from, to)) = self.selection() else {
			return;
		};
		let mut chars: Vec<char> = self.internal.chars().collect();
		chars.drain(from..to);
		self.internal = chars.into_iter().collect();
		self.cursor = from;
		self.anchor = from;
	}
}

fn is_clipboard_key(code: u16) -> bool {
	[KEY_A, KEY_C, KEY_V, KEY_X].contains(&code)
}

/// The keys a text box ignores: Caps Lock, the modifier keys and the function keys (I25).
fn is_ignored_key(code: u16) -> bool {
	code == KEY_CAPS_LOCK
		|| CONTROL_KEYS.contains(&code)
		|| SHIFT_KEYS.contains(&code)
		|| ALT_KEYS.contains(&code)
		|| is_function_key(code)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn typed(
		editor: &mut TextEditor,
		text: &str,
	) -> Vec<TextCallback> {
		let mut told = Vec::new();
		let mut clipboard = String::new();
		for character in text.chars() {
			told.extend(editor.handle(
				TextEntryEvent::character(character),
				Modifiers::default(),
				&mut clipboard,
			));
		}
		told
	}

	fn key(
		editor: &mut TextEditor,
		code: u16,
	) -> Vec<TextCallback> {
		editor.handle(TextEntryEvent::key(code), Modifiers::default(), &mut String::new())
	}

	#[test]
	fn typing_inserts_at_the_cursor_and_tells_the_lua_each_time() {
		let mut editor = TextEditor::default();
		let told = typed(&mut editor, "abc");
		assert_eq!(told, vec![TextCallback::TextChanged; 3]);
		assert_eq!((editor.internal_text(), editor.cursor()), ("abc", 3));
		assert_eq!(editor.text(), "", "the text catches up at the next update");
		editor.update();
		assert_eq!(editor.text(), "abc");
	}

	#[test]
	fn backspace_and_left_edit_in_the_middle() {
		let mut editor = TextEditor::default();
		typed(&mut editor, "abc");
		key(&mut editor, KEY_BACKSPACE);
		key(&mut editor, KEY_LEFT);
		key(&mut editor, KEY_LEFT);
		typed(&mut editor, "x");
		assert_eq!((editor.internal_text(), editor.cursor()), ("xab", 1));
	}

	#[test]
	fn select_all_then_a_letter_replaces_everything() {
		let mut editor = TextEditor::default();
		typed(&mut editor, "xab");
		let mut clipboard = String::new();
		let control = Modifiers {
			shift: false,
			control: true,
		};
		editor.handle(TextEntryEvent::key(KEY_A), control, &mut clipboard);
		typed(&mut editor, "z");
		assert_eq!(editor.internal_text(), "z");
	}

	#[test]
	fn enter_tab_and_escape_are_told_to_the_lua() {
		let mut editor = TextEditor::default();
		assert_eq!(key(&mut editor, KEY_ENTER), vec![TextCallback::CommandEntered]);
		assert_eq!(
			key(&mut editor, KEY_TAB),
			vec![TextCallback::OtherKey(KEY_TAB), TextCallback::SwitchChatStream]
		);
		assert_eq!(key(&mut editor, KEY_ESCAPE), vec![TextCallback::OtherKey(KEY_ESCAPE)]);
	}

	#[test]
	fn the_length_limit_cuts_at_the_update_and_the_fourth_letter_is_still_typed() {
		let mut editor = TextEditor {
			max_text_length: 3,
			..TextEditor::default()
		};
		let told = typed(&mut editor, "1234");
		assert_eq!(told.len(), 4);
		editor.update();
		assert_eq!(editor.text(), "123");
	}

	#[test]
	fn the_number_and_letter_filters_keep_what_the_spec_lists() {
		let mut numbers = TextEditor {
			only_numbers: true,
			..TextEditor::default()
		};
		typed(&mut numbers, "1a-.2");
		assert_eq!(numbers.internal_text(), "1-.2");
		let mut letters = TextEditor {
			only_text: true,
			..TextEditor::default()
		};
		typed(&mut letters, "1aB");
		assert_eq!(letters.internal_text(), "aB");
	}

	#[test]
	fn upper_case_is_applied_at_the_update() {
		let mut editor = TextEditor {
			force_upper_case: true,
			..TextEditor::default()
		};
		typed(&mut editor, "q");
		editor.update();
		assert_eq!(editor.text(), "Q");
	}

	#[test]
	fn ignore_first_drops_the_characters_of_one_queue() {
		let mut editor = TextEditor {
			ignore_first: true,
			..TextEditor::default()
		};
		typed(&mut editor, "ab");
		editor.end_of_queue();
		typed(&mut editor, "c");
		assert_eq!(editor.internal_text(), "c");
	}

	#[test]
	fn cut_and_paste_use_the_clipboard_and_only_paste_tells_the_lua() {
		let mut editor = TextEditor::default();
		typed(&mut editor, "hello");
		editor.select_all();
		let mut clipboard = String::new();
		let control = Modifiers {
			shift: false,
			control: true,
		};
		let cut = editor.handle(TextEntryEvent::key(KEY_X), control, &mut clipboard);
		assert!(cut.is_empty() && clipboard == "hello" && editor.internal_text().is_empty());
		let paste = editor.handle(TextEntryEvent::key(KEY_V), control, &mut clipboard);
		assert_eq!(paste, vec![TextCallback::TextChanged]);
		assert_eq!(editor.internal_text(), "hello");
	}

	#[test]
	fn a_multiple_line_box_breaks_lines_up_to_its_maximum() {
		let mut editor = TextEditor {
			multiple_line: true,
			max_lines: 2,
			..TextEditor::default()
		};
		typed(&mut editor, "a");
		key(&mut editor, KEY_ENTER);
		typed(&mut editor, "b");
		key(&mut editor, KEY_ENTER);
		assert_eq!(editor.internal_text(), "a\nb");
	}

	#[test]
	fn shift_with_an_arrow_extends_the_selection() {
		let mut editor = TextEditor::default();
		typed(&mut editor, "abc");
		let shift = Modifiers {
			shift: true,
			control: false,
		};
		editor.handle(TextEntryEvent::key(KEY_LEFT), shift, &mut String::new());
		assert_eq!(editor.selection(), Some((2, 3)));
	}
}

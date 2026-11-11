//! The drawing of a text entry box (spec/ui/fonts-and-text.md F26 to F28): the frame, the lines of text in a clip inside the box, the
//! placeholder, the selection and the blinking cursor. The generic render of the element runs first (the Lua table's `render`), this after it.

use pz_assets::LoadedFont;
use pz_ui::logic::draw::rectangle::{RectangleCall, filled_rectangle};
use pz_ui::logic::draw::text_measure::measure_width;
use pz_ui::logic::draw::text_quads::{TextAnchor, TextCall, draw_text};
use pz_ui::{ClipEdit, ElementId, ElementPlace, PixelRect, Tint};

use super::ClientState;
use super::text_box_state::TextBoxState;
use super::text_entry::inset;

/// The colours of the frame (red, green, blue, alpha of 255): while editing and otherwise (F28).
const FRAME_EDITING: [f64; 4] = [50.0, 50.0, 127.0, 212.0];
const FRAME_STANDARD: [f64; 4] = [50.0, 50.0, 50.0, 212.0];
/// The cursor's colour and the selection's (F28).
const CURSOR_COLOUR: [f64; 4] = [170.0, 170.0, 220.0, 240.0];
const SELECTION_COLOUR: [f64; 4] = [100.0, 100.0, 220.0, 160.0];
/// The cursor blinks on for 12 and off for 8 units of a thirtieth of a second (F28).
const BLINK_ON_UNITS: f64 = 12.0;
const BLINK_PERIOD_UNITS: f64 = 20.0;
const UNIT_MS: f64 = 1000.0 / 30.0;
/// The width a multi-line box reserves for its scroll bar (F26).
const SCROLL_BAR_WIDTH: f32 = 17.0;
/// The character a masked box draws for each character.
const MASK_CHARACTER: char = '*';

fn colour(rgba: [f64; 4]) -> Tint {
	Tint::new(rgba[0] / 255.0, rgba[1] / 255.0, rgba[2] / 255.0, rgba[3] / 255.0)
}

/// One displayed line: where its text starts in the box's text, in characters, and what it shows.
struct DisplayLine {
	start: usize,
	text: String,
}

/// Draws the box. Nothing is drawn for an element that is not a box or has no font.
pub fn draw(
	state: &ClientState,
	id: ElementId,
) {
	let Some(entry) = state.text_boxes.borrow().get(&id).cloned() else {
		return;
	};
	let Some(font) = state.fonts.borrow().font(&entry.font) else {
		return;
	};
	let (place, size) = {
		let tree = state.tree.borrow();
		let Some(element) = tree.get(id) else {
			return;
		};
		let place = ElementPlace {
			x: tree.absolute_x(id),
			y: tree.absolute_y(id),
			scroll_x: 0.0,
			scroll_y: 0.0,
			visible: element.visible,
		};
		(place, (element.width, element.height))
	};
	let mut frame = state.frame.borrow_mut();
	let mut push = |quad: Option<pz_ui::Quad>| {
		if let Some(quad) = quad {
			frame.push_quad(quad);
		}
	};
	// pzr:dev D204 a frame the Lua turns on is one flat rectangle, not the stock's nine stretched pieces
	if entry.has_frame {
		let tint = if entry.doing_entry {
			FRAME_EDITING
		} else {
			FRAME_STANDARD
		};
		push(rectangle(&place, 0.0, 0.0, size.0, size.1, colour(tint)));
	}
	let edge = inset(entry.has_frame);
	frame.push_clip(ClipEdit::Rectangle(clip_rectangle(&place, size)));
	let lines = display_lines(&entry, &font, size.0 - 2.0 * edge - line_wrap_reserve(&entry));
	let height = font.font.line_height() as f32;
	let scroll = horizontal_scroll(&entry, &font, &lines, size.0 - 2.0 * edge);
	drop(frame);
	draw_contents(state, &place, &entry, &font, &lines, (edge, height, scroll));
	state.frame.borrow_mut().push_clip(ClipEdit::Clear);
}

fn clip_rectangle(
	place: &ElementPlace,
	size: (f32, f32),
) -> PixelRect {
	PixelRect {
		x: place.x,
		y: place.y,
		width: size.0 as i32,
		height: size.1 as i32,
	}
}

fn rectangle(
	place: &ElementPlace,
	x: f32,
	y: f32,
	width: f32,
	height: f32,
	tint: Tint,
) -> Option<pz_ui::Quad> {
	filled_rectangle(
		place,
		RectangleCall {
			x: f64::from(x),
			y: f64::from(y),
			width: f64::from(width),
			height: f64::from(height),
			tint,
			skips_off_screen: false,
		},
	)
}

/// A multi-line box keeps room for its scroll bar; a single line does not wrap.
fn line_wrap_reserve(entry: &TextBoxState) -> f32 {
	if entry.editor.multiple_line {
		SCROLL_BAR_WIDTH
	} else {
		0.0
	}
}

/// The text the box shows: masked boxes show one `*` for each character.
fn shown_text(entry: &TextBoxState) -> String {
	let text = entry.editor.internal_text();
	if entry.masked {
		text.chars().map(|_| MASK_CHARACTER).collect()
	} else {
		text.to_owned()
	}
}

/// The lines of the text: a single-line box has one; a multi-line box breaks at line feeds and wraps at spaces before a word that would make a
/// line reach `limit` pixels (F26).
fn display_lines(
	entry: &TextBoxState,
	font: &LoadedFont,
	limit: f32,
) -> Vec<DisplayLine> {
	let text = shown_text(entry);
	if !entry.editor.multiple_line {
		return vec![DisplayLine {
			start: 0,
			text,
		}];
	}
	let mut lines = Vec::new();
	let mut start = 0;
	for paragraph in text.split('\n') {
		lines.extend(wrap_paragraph(paragraph, start, font, limit));
		start += paragraph.chars().count() + 1;
	}
	lines
}

fn wrap_paragraph(
	paragraph: &str,
	start: usize,
	font: &LoadedFont,
	limit: f32,
) -> Vec<DisplayLine> {
	let mut lines = Vec::new();
	let mut current = String::new();
	let mut current_start = start;
	let mut consumed = 0;
	for word in paragraph.split_inclusive(' ') {
		let tentative = format!("{current}{word}");
		if !current.is_empty() && measure_width(font, tentative.trim_end()) as f32 >= limit {
			lines.push(DisplayLine {
				start: current_start,
				text: std::mem::take(&mut current),
			});
			current_start = start + consumed;
		}
		current.push_str(word);
		consumed += word.chars().count();
	}
	lines.push(DisplayLine {
		start: current_start,
		text: current,
	});
	lines
}

/// The line and the column (in characters) of a character offset.
fn line_of(
	lines: &[DisplayLine],
	at: usize,
) -> (usize, usize) {
	let found = lines.iter().rposition(|line| line.start <= at).unwrap_or(0);
	(found, at - lines[found].start.min(at))
}

/// The pixel x of a column of a line.
fn pen_x(
	font: &LoadedFont,
	line: &DisplayLine,
	column: usize,
) -> f32 {
	let prefix: String = line.text.chars().take(column).collect();
	measure_width(font, &prefix) as f32
}

/// A single-line box scrolls to keep the cursor visible; the scroll is zero while the whole text fits (F26).
fn horizontal_scroll(
	entry: &TextBoxState,
	font: &LoadedFont,
	lines: &[DisplayLine],
	width: f32,
) -> f32 {
	if entry.editor.multiple_line {
		return 0.0;
	}
	let cursor_x = pen_x(font, &lines[0], entry.editor.cursor());
	(cursor_x - width).max(0.0)
}

fn draw_contents(
	state: &ClientState,
	place: &ElementPlace,
	entry: &TextBoxState,
	font: &LoadedFont,
	lines: &[DisplayLine],
	(edge, height, scroll): (f32, f32, f32),
) {
	let mut frame = state.frame.borrow_mut();
	let mut push = |quads: Vec<pz_ui::Quad>| {
		for quad in quads {
			frame.push_quad(quad);
		}
	};
	let empty = entry.editor.internal_text().is_empty();
	for (index, line) in lines.iter().enumerate() {
		let (text, tint) = if empty && !entry.doing_entry && !entry.placeholder.is_empty() {
			(entry.placeholder.as_str(), entry.placeholder_colour)
		} else {
			(line.text.as_str(), entry.text_colour)
		};
		let call = TextCall {
			x: f64::from(edge - scroll),
			y: f64::from(edge + index as f32 * height),
			tint: Tint::new(
				f64::from(tint[0]),
				f64::from(tint[1]),
				f64::from(tint[2]),
				f64::from(tint[3]),
			),
			anchor: TextAnchor::Left,
			skips_off_screen: false,
		};
		push(draw_text(place, font, text, call));
	}
	if let Some((from, to)) = entry.editor.selection() {
		push(selection_rectangles(place, font, lines, (from, to), (edge, height, scroll)));
	}
	if entry.doing_entry && cursor_is_on(state, entry) {
		let (line, column) = line_of(lines, entry.editor.cursor());
		let x = edge - scroll + pen_x(font, &lines[line], column);
		let y = edge + line as f32 * height;
		push(rectangle(place, x, y, 1.0, height, colour(CURSOR_COLOUR)).into_iter().collect());
	}
}

fn selection_rectangles(
	place: &ElementPlace,
	font: &LoadedFont,
	lines: &[DisplayLine],
	(from, to): (usize, usize),
	(edge, height, scroll): (f32, f32, f32),
) -> Vec<pz_ui::Quad> {
	let mut quads = Vec::new();
	for (index, line) in lines.iter().enumerate() {
		let line_end = line.start + line.text.chars().count();
		let (begin, end) = (from.max(line.start), to.min(line_end));
		if begin > end || (begin == end && from != to && line.start != begin) {
			continue;
		}
		let left = pen_x(font, line, begin - line.start);
		let right = pen_x(font, line, end - line.start);
		quads.extend(rectangle(
			place,
			edge - scroll + left,
			edge + index as f32 * height,
			right - left,
			height,
			colour(SELECTION_COLOUR),
		));
	}
	quads
}

/// Whether the blink is in its on part now: on for 12 units and off for 8, from the last time the blink restarted (F28).
fn cursor_is_on(
	state: &ClientState,
	entry: &TextBoxState,
) -> bool {
	let units = ((state.now_ms.get() - entry.blink_started_ms) / UNIT_MS).max(0.0);
	units % BLINK_PERIOD_UNITS < BLINK_ON_UNITS
}

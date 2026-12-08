//! The tooltip of the moodle under the pointer: a black box to the left of the icon with the display name and the description, right-aligned (spec/ui/body-and-moodles.md BM6).

use pz_ui::logic::draw::rectangle::{RectangleCall, filled_rectangle};
use pz_ui::logic::draw::text_measure::measure_width;
use pz_ui::logic::draw::text_quads::{TextAnchor, TextCall, draw_text};
use pz_ui::{ElementPlace, Tint};

use super::ClientState;
use super::moodle_panel_place::slot_step;
use super::moodle_panel_state::MoodlePanelState;
use super::moodle_text::{description, display_name};

/// The font of both lines.
const TOOLTIP_FONT: &str = "Small";
/// The text ends this far to the left of the icon (BM6).
const GAP_TO_ICON: f64 = 10.0;
/// The box is wider than its widest line by this much and taller than its two lines by `HEIGHT_PADDING` (BM6).
const WIDTH_PADDING: f64 = 12.0;
const HEIGHT_PADDING: f64 = 4.0;
/// The box is black at 60 percent; the name is white and the description grey 0.8 (BM6).
const BOX_ALPHA: f64 = 0.6;
const DESCRIPTION_GREY: f64 = 0.8;

// pzr:dev D1716 the tooltip's vertical place (centred on the slot) and the 6 pixel margin each side of the text are our choice: no capture of the stock's tooltip exists
/// Draws the tooltip of the slot the pointer is over, when it is over one.
pub fn draw_tooltip(
	state: &ClientState,
	place: &ElementPlace,
	panel: &MoodlePanelState,
	icon_size: u32,
) {
	let (pointer_x, pointer_y) = state.pointer.get();
	let (left, top) = (f64::from(place.x), f64::from(place.y));
	if f64::from(pointer_x) < left || f64::from(pointer_x) >= left + f64::from(icon_size) {
		return;
	}
	let Some(kind) = panel.kind_at((f64::from(pointer_y) - top) as f32, icon_size) else {
		return;
	};
	let Some(font) = state.fonts.borrow().font(TOOLTIP_FONT) else {
		return;
	};
	let slot = &panel.slots[kind.index()];
	let name = display_name(state, kind, slot.level);
	let details = description(state, kind, slot.level);
	let line_height = f64::from(font.font.line_height());
	let widest = f64::from(measure_width(&font, &name).max(measure_width(&font, &details)));
	let right = -GAP_TO_ICON;
	let slot_top = f64::from(slot.top.unwrap_or(0.0));
	let box_height = line_height * 2.0 + HEIGHT_PADDING;
	let box_top = slot_top + (f64::from(slot_step(state)) - box_height) / 2.0;
	let mut frame = state.frame.borrow_mut();
	let shade = RectangleCall {
		x: right - widest - WIDTH_PADDING / 2.0,
		y: box_top,
		width: widest + WIDTH_PADDING,
		height: box_height,
		tint: Tint::new(0.0, 0.0, 0.0, BOX_ALPHA),
		skips_off_screen: false,
	};
	if let Some(quad) = filled_rectangle(place, shade) {
		frame.push_quad(quad);
	}
	let lines = [(&name, Tint::white(1.0), 0.0), (&details, grey(), line_height)];
	for (text, tint, down) in lines {
		let call = TextCall {
			x: right,
			y: box_top + HEIGHT_PADDING / 2.0 + down,
			tint,
			anchor: TextAnchor::Right,
			skips_off_screen: false,
		};
		for quad in draw_text(place, &font, text, call) {
			frame.push_quad(quad);
		}
	}
}

fn grey() -> Tint {
	Tint::new(DESCRIPTION_GREY, DESCRIPTION_GREY, DESCRIPTION_GREY, 1.0)
}

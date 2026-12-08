//! The drawing of a moodle panel: for every shown moodle the tinted background, the border and the moodle's own picture, moved sideways by its wiggle, then the
//! tooltip of the slot under the pointer (spec/ui/body-and-moodles.md BM2 to BM6). The generic render of the element runs first.

use std::rc::Rc;

use pz_assets::ResolvedTexture;
use pz_ui::logic::draw::texture_plain::draw_texture;
use pz_ui::{ElementId, ElementPlace, Tint};

use super::ClientState;
use super::moodle_background::background_colour;
use super::moodle_kind::MoodleKind;
use super::moodle_panel_place::icon_size;
use super::moodle_panel_state::MoodlePanelState;
use super::moodle_tooltip_draw::draw_tooltip;
use super::option_special_members::{bad_highlight_colour, good_highlight_colour};

const BACKGROUND_FILE: &str = "_Moodles_BGsolid.png";
const BORDER_FILE: &str = "_Moodles_BGoutline.png";
const OPAQUE: f64 = 1.0;

/// The three pictures every slot is made of, for one icon size.
struct SlotPictures {
	background: Rc<ResolvedTexture>,
	border: Rc<ResolvedTexture>,
}

/// Draws the panel `id` and moves the wiggle and the blink on by one rendered frame.
pub fn draw(
	state: &ClientState,
	id: ElementId,
) {
	let Some(place) = place_of(state, id) else {
		return;
	};
	advance_frame(state, id);
	let Some(panel) = state.moodle_panel_states.borrow().get(&id).cloned() else {
		return;
	};
	let size = icon_size(state);
	let Some(pictures) = slot_pictures(state, size) else {
		return;
	};
	for kind in &panel.order {
		draw_slot(state, &place, &panel, *kind, &pictures, size);
	}
	draw_tooltip(state, &place, &panel, size);
}

fn place_of(
	state: &ClientState,
	id: ElementId,
) -> Option<ElementPlace> {
	let tree = state.tree.borrow();
	let element = tree.get(id)?;
	Some(ElementPlace {
		x: tree.absolute_x(id),
		y: tree.absolute_y(id),
		scroll_x: 0.0,
		scroll_y: 0.0,
		visible: element.visible,
	})
}

/// The wiggle's phase moves by the time since the last render, and the blink by a frame (BM4, BM5).
fn advance_frame(
	state: &ClientState,
	id: ElementId,
) {
	let milliseconds = state.ui_clock.get().1 as f32;
	let rate = state.performance.frame_rate.get() as f32;
	let blinking = state.blinking_moodle.get().is_some();
	if let Some(panel) = state.moodle_panel_states.borrow_mut().get_mut(&id) {
		for slot in &mut panel.slots {
			slot.advance_phase(milliseconds);
		}
		panel.blink.step(blinking, rate);
	}
}

fn slot_pictures(
	state: &ClientState,
	size: u32,
) -> Option<SlotPictures> {
	Some(SlotPictures {
		background: texture_in_folder(state, size, BACKGROUND_FILE)?,
		border: texture_in_folder(state, size, BORDER_FILE)?,
	})
}

/// The picture `file` of the icon-size folder, when the install has it.
fn texture_in_folder(
	state: &ClientState,
	size: u32,
	file: &str,
) -> Option<Rc<ResolvedTexture>> {
	let mut book = state.textures.borrow_mut();
	let object = book.object_for(&format!("media/ui/Moodles/{size}/{file}"))?;
	book.texture(object)
}

fn draw_slot(
	state: &ClientState,
	place: &ElementPlace,
	panel: &MoodlePanelState,
	kind: MoodleKind,
	pictures: &SlotPictures,
	size: u32,
) {
	let slot = &panel.slots[kind.index()];
	let Some(top) = slot.top else {
		return;
	};
	let left = f64::from(slot.sideways());
	let top = f64::from(top);
	let highlight = if kind.is_good() {
		good_highlight_colour(state)
	} else {
		bad_highlight_colour(state)
	};
	let [red, green, blue] = background_colour(slot.level, highlight);
	let blink_alpha = if state.blinking_moodle.get() == Some(kind) {
		f64::from(panel.blink.alpha)
	} else {
		OPAQUE
	};
	let own = texture_in_folder(state, size, &kind.picture_file());
	let mut frame = state.frame.borrow_mut();
	let mut put = |texture: &ResolvedTexture, tint: Tint| {
		if let Some(quad) = draw_texture(place, texture, left, top, tint) {
			frame.push_quad(quad);
		}
	};
	put(&pictures.background, Tint::new(f64::from(red), f64::from(green), f64::from(blue), OPAQUE));
	put(&pictures.border, Tint::white(blink_alpha));
	if let Some(own) = own {
		put(&own, Tint::white(blink_alpha));
	}
}

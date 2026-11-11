//! The text draw methods of an element (spec/ui/drawing.md D25 to D29, spec/ui/fonts-and-text.md F10 to F13): `DrawText`, `DrawTextUntrimmed`,
//! `DrawTextCentre`, `DrawTextRight` and `drawTextWithBackground`. Each has a form with a font first and a form without one, which uses the
//! `Small` font; `DrawText` has a form with a scale.

use pz_assets::LoadedFont;
use pz_lua::{Exception, ParamType, Return};
use pz_ui::Tint;
use pz_ui::logic::draw::rectangle::{RectangleCall, filled_rectangle};
use pz_ui::logic::draw::text_measure::measure_width;
use pz_ui::logic::draw::text_quads::{TextAnchor, TextCall, draw_text, draw_text_zoomed};

use super::ClientState;
use super::draw_arguments::{font_arg, number, place_of, push_quad, push_quads, tint_args};
use super::state_class::{Cx, StateClass, nothing};
use crate::support::params::{DOUBLE, TEXT, class};

type Context<'a, 'b> = Cx<'a, 'b, ClientState>;
type Class = StateClass<ClientState>;

/// The class of the font enumeration's values.
const FONT_CLASS: &str = "UIFont";

/// One kind of text call: its name, which end of the text the position names, and whether the skip rule of D25 applies.
struct Kind {
	name: &'static str,
	anchor: TextAnchor,
	skips_off_screen: bool,
}

const KINDS: [Kind; 4] = [
	Kind {
		name: "DrawText",
		anchor: TextAnchor::Left,
		skips_off_screen: true,
	},
	Kind {
		name: "DrawTextUntrimmed",
		anchor: TextAnchor::Left,
		skips_off_screen: false,
	},
	Kind {
		name: "DrawTextCentre",
		anchor: TextAnchor::Centre,
		skips_off_screen: false,
	},
	Kind {
		name: "DrawTextRight",
		anchor: TextAnchor::Right,
		skips_off_screen: false,
	},
];

fn params(
	with_font: bool,
	numbers: usize,
) -> Vec<ParamType> {
	let mut list = Vec::new();
	if with_font {
		list.push(class(FONT_CLASS));
	}
	list.push(TEXT);
	list.extend(vec![DOUBLE; numbers]);
	list
}

/// Adds the text draw methods to an element class.
pub fn with_text_members(class_def: Class) -> Class {
	let mut result = class_def;
	for kind in &KINDS {
		for with_font in [true, false] {
			let (anchor, skips) = (kind.anchor, kind.skips_off_screen);
			result = result.method(kind.name, &params(with_font, 6), "void", move |c| {
				draw_string(c, with_font, anchor, skips, false)
			});
		}
	}
	// The form with a scale after y: only `DrawText` has it, and only with a font.
	result = result.method("DrawText", &params(true, 7), "void", |c| {
		draw_string(c, true, TextAnchor::Left, false, true)
	});
	result.method(
		"drawTextWithBackground",
		&[
			class(FONT_CLASS),
			TEXT,
			DOUBLE,
			DOUBLE,
			DOUBLE,
			DOUBLE,
			DOUBLE,
			DOUBLE,
			DOUBLE,
			DOUBLE,
			DOUBLE,
			DOUBLE,
			DOUBLE,
			DOUBLE,
		],
		"void",
		draw_text_with_background,
	)
}

/// One text call: with a font the arguments are `(font, text, x, y, ...)`, without one `(text, x, y, ...)`; the scaled form has the scale after y.
fn draw_string(
	c: &Context<'_, '_>,
	with_font: bool,
	anchor: TextAnchor,
	skips_off_screen: bool,
	zoomed: bool,
) -> Result<Return, Exception> {
	let first = usize::from(with_font);
	let place = place_of(c)?;
	let Some(text) = c.text(first) else {
		return nothing();
	};
	let Some(font) = (if with_font {
		font_arg(c, 0)
	} else {
		default_font(c)
	}) else {
		return nothing();
	};
	let (x, y) = (number(c, first + 1), number(c, first + 2));
	let after = first + 3;
	let (zoom, colour_at) = if zoomed {
		(Some(number(c, after)), after + 1)
	} else {
		(None, after)
	};
	let call = TextCall {
		x,
		y,
		tint: tint_args(c, colour_at),
		anchor,
		skips_off_screen,
	};
	let quads = match zoom {
		Some(zoom) if zoom > 0.0 => draw_text_zoomed(&place, &font, text, call, zoom),
		_ => draw_text(&place, &font, text, call),
	};
	push_quads(c, quads);
	nothing()
}

fn default_font(c: &Context<'_, '_>) -> Option<std::sync::Arc<LoadedFont>> {
	c.state.fonts.borrow().font(pz_assets::DEFAULT_FONT)
}

/// `drawTextWithBackground(font, text, x, y, r, g, b, a, padX, padY, bgR, bgG, bgB, bgA)` (D29): first a rectangle at `(x - padX, y - padY)`
/// of the measured width plus twice the padding by one line height plus twice the padding, then the text.
fn draw_text_with_background(c: &Context<'_, '_>) -> Result<Return, Exception> {
	let place = place_of(c)?;
	let (Some(text), Some(font)) = (c.text(1), font_arg(c, 0)) else {
		return nothing();
	};
	let (x, y) = (number(c, 2), number(c, 3));
	let (pad_x, pad_y) = (number(c, 8), number(c, 9));
	let width = f64::from(measure_width(&font, text));
	let height = f64::from(font.font.line_height());
	push_quad(
		c,
		filled_rectangle(
			&place,
			RectangleCall {
				x: x - pad_x,
				y: y - pad_y,
				width: width + 2.0 * pad_x,
				height: height + 2.0 * pad_y,
				tint: tint_args(c, 10),
				skips_off_screen: false,
			},
		),
	);
	let call = TextCall {
		x,
		y,
		tint: Tint::new(number(c, 4), number(c, 5), number(c, 6), number(c, 7)),
		anchor: TextAnchor::Left,
		skips_off_screen: true,
	};
	push_quads(c, draw_text(&place, &font, text, call));
	nothing()
}

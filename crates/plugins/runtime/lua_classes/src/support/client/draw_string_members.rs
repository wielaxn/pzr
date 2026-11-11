//! The text draw methods of the text manager (spec/ui/fonts-and-text.md F10 to F13, spec/ui/drawing.md D25 to D28): `DrawString`,
//! `DrawStringCentre`, `DrawStringRight`, `DrawStringUntrimmed` and `DrawStringCentreDefered`. They are the window-level form of the element's text
//! calls: the position is a window position, with no element offset and no scroll. The font comes first (`UIFont` or, for the centred form, a font
//! object), or is left out and is `Small`; a call without colour draws white.

use std::sync::Arc;

use pz_assets::LoadedFont;
use pz_lua::{Exception, ParamType, Return};
use pz_ui::logic::draw::text_quads::{TextAnchor, TextCall, draw_text, draw_text_zoomed};
use pz_ui::{ElementPlace, Tint};

use super::ClientState;
use super::draw_arguments::{number, push_quads, tint_args};
use super::state_class::{Cx, StateClass, nothing};
use crate::classes::zombie::ui::text_manager::{FONT_CLASS as FONT_OBJECT_CLASS, font_of_object};
use crate::support::params::{DOUBLE, TEXT, class};

type Context<'a, 'b> = Cx<'a, 'b, ClientState>;
type Class = StateClass<ClientState>;

/// The class of the font enumeration's values.
const ENUM_FONT_CLASS: &str = "UIFont";

/// One kind of text call: its name, which end of the text the position names, and whether the skip rule of D25 applies.
struct Kind {
	name: &'static str,
	anchor: TextAnchor,
	skips_off_screen: bool,
}

const KINDS: [Kind; 4] = [
	Kind {
		name: "DrawString",
		anchor: TextAnchor::Left,
		skips_off_screen: true,
	},
	Kind {
		name: "DrawStringUntrimmed",
		anchor: TextAnchor::Left,
		skips_off_screen: false,
	},
	Kind {
		name: "DrawStringCentre",
		anchor: TextAnchor::Centre,
		skips_off_screen: false,
	},
	Kind {
		name: "DrawStringRight",
		anchor: TextAnchor::Right,
		skips_off_screen: false,
	},
];

/// How the font is given.
#[derive(Clone, Copy)]
enum FontArg {
	/// A value of the font enumeration, the first argument.
	Named,
	/// A font object, the first argument.
	Object,
	/// None: the `Small` font.
	Default,
}

/// The parameter types of a text call: the font if given, x, y, the zoom if there is one, the text, and the four colour numbers if there are any.
fn params(
	font: FontArg,
	zoomed: bool,
	coloured: bool,
) -> Vec<ParamType> {
	let mut list = match font {
		FontArg::Named => vec![class(ENUM_FONT_CLASS)],
		FontArg::Object => vec![class(FONT_OBJECT_CLASS)],
		FontArg::Default => Vec::new(),
	};
	list.extend([DOUBLE, DOUBLE]);
	if zoomed {
		list.push(DOUBLE);
	}
	list.push(TEXT);
	if coloured {
		list.extend([DOUBLE; 4]);
	}
	list
}

/// Adds the window-level text calls to the text manager class.
pub fn with_string_members(class_def: Class) -> Class {
	let mut result = class_def;
	for kind in &KINDS {
		let (anchor, skips) = (kind.anchor, kind.skips_off_screen);
		result = result.method(kind.name, &params(FontArg::Named, false, true), "void", move |c| {
			draw_string(c, FontArg::Named, anchor, skips, false)
		});
		result =
			result.method(kind.name, &params(FontArg::Default, false, true), "void", move |c| {
				draw_string(c, FontArg::Default, anchor, skips, false)
			});
	}
	result = result
		.method("DrawString", &params(FontArg::Default, false, false), "void", |c| {
			draw_string(c, FontArg::Default, TextAnchor::Left, true, false)
		})
		.method("DrawString", &params(FontArg::Named, true, true), "void", |c| {
			draw_string(c, FontArg::Named, TextAnchor::Left, false, true)
		})
		.method("DrawStringCentre", &params(FontArg::Object, false, true), "void", |c| {
			draw_string(c, FontArg::Object, TextAnchor::Centre, false, false)
		});
	result
}

/// One text call. The arguments are `[font] x y [zoom] text [r g b a]`.
fn draw_string(
	c: &Context<'_, '_>,
	font: FontArg,
	anchor: TextAnchor,
	skips_off_screen: bool,
	zoomed: bool,
) -> Result<Return, Exception> {
	let first = usize::from(!matches!(font, FontArg::Default));
	let zoom_at = first + 2;
	let text_at = first + 2 + usize::from(zoomed);
	let Some(text) = c.text(text_at) else {
		return nothing();
	};
	let Some(font) = font_of_call(c, font) else {
		return nothing();
	};
	let has_colour = c.call().args.len() > text_at + 1;
	let tint = if has_colour {
		tint_args(c, text_at + 1)
	} else {
		Tint::white(1.0)
	};
	let call = TextCall {
		x: number(c, first),
		y: number(c, first + 1),
		tint,
		anchor,
		skips_off_screen,
	};
	let zoom = zoomed.then(|| number(c, zoom_at));
	let quads = match zoom {
		Some(zoom) if zoom > 0.0 => {
			draw_text_zoomed(&ElementPlace::WINDOW, &font, text, call, zoom)
		}
		_ => draw_text(&ElementPlace::WINDOW, &font, text, call),
	};
	push_quads(c, quads);
	nothing()
}

fn font_of_call(
	c: &Context<'_, '_>,
	font: FontArg,
) -> Option<Arc<LoadedFont>> {
	match font {
		FontArg::Named => {
			let name = c.constant_text(0).unwrap_or_else(|| pz_assets::DEFAULT_FONT.to_string());
			c.state.fonts.borrow().font(&name)
		}
		FontArg::Object => font_of_object(c.state, c.object_raw(0)?),
		FontArg::Default => c.state.fonts.borrow().font(pz_assets::DEFAULT_FONT),
	}
}

//! The Lua class `zombie.ui.TextDrawObject`: a text with square-bracket tags for colour, font, images and line breaks, measured and drawn by the
//! engine. spec/ui/fonts-and-text.md F22 to F25.
//!
//! The settings (what tags are read, the default font and colour, the outline, the alignment, the limit of characters in a line) are given before
//! `ReadString`; reading the string lays it out, so `getWidth` and `getHeight` answer from the last reading.

use std::rc::Rc;

use pz_lua::{ClassDef, Exception, ParamType, Return};
use pz_ui::logic::rich_text::settings::{Alignment, RichTextSettings};

use crate::support::client::rich_text_object::RichTextObject;
use crate::support::client::state_class::{Cx, StateClass, nothing};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{BOOLEAN, DOUBLE, FLOAT, INT, TEXT, class};

pub const LONG_NAME: &str = "zombie.ui.TextDrawObject";
pub const CLASS_NAME: &str = "TextDrawObject";
const FONT_CLASS: &str = "UIFont";
const ALIGN_CLASS: &str = "TextDrawHorizontal";
/// The channel range of the colours given as whole numbers.
const CHANNEL_MAX: f32 = 255.0;
/// The alpha of a draw that gives none.
const OPAQUE: f64 = 1.0;

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// Runs `f` on the object the call was made on.
fn on_object<R>(
	c: &Cx<'_, '_, ClientState>,
	f: impl FnOnce(&mut RichTextObject) -> R,
) -> Result<R, Exception> {
	c.state.rich_texts.with(c.call(), f)
}

/// The whole-number channel of a colour given as 0 to 255 or as 0 to 1: a float colour is scaled.
fn byte(value: f32) -> u8 {
	value.round().clamp(0.0, CHANNEL_MAX) as u8
}

fn unit_byte(value: f32) -> u8 {
	byte(value * CHANNEL_MAX)
}

/// The alignment a name or enumeration value stands for: left, right, else centre (F24).
fn alignment_of(text: &str) -> Alignment {
	match text.to_ascii_lowercase().chars().next() {
		Some('l') => Alignment::Left,
		Some('r') => Alignment::Right,
		_ => Alignment::Centre,
	}
}

/// A new object with the colour and switches the constructor gives (F22).
fn constructed(c: &Cx<'_, '_, ClientState>) -> Return {
	let settings = RichTextSettings {
		default_colour: [byte(c.float32(0)), byte(c.float32(1)), byte(c.float32(2))],
		allow_bbcode: c.bool(3),
		allow_images: c.bool(4),
		allow_chat_icons: c.bool(5),
		allow_colours: c.bool(6),
		allow_fonts: c.bool(7),
		equalize_line_heights: c.bool(8),
		..RichTextSettings::default()
	};
	c.state.rich_texts.make(CLASS_NAME, RichTextObject::new(settings))
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	let font = class(FONT_CLASS);
	let constructor_params = [INT, INT, INT, BOOLEAN, BOOLEAN, BOOLEAN, BOOLEAN, BOOLEAN, BOOLEAN];
	let object = StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.constructor(&constructor_params, |c| Ok(constructed(c)))
		.method("ReadString", &[TEXT], "void", |c| read_string(c, 0, 0))
		.method("ReadString", &[TEXT, INT], "void", |c| read_string(c, 0, c.int(1) as usize))
		.method("ReadString", &[font.clone(), TEXT, INT], "void", |c| {
			let name = c.constant_text(0);
			on_object(c, |object| {
				if let Some(name) = name {
					object.settings.default_font = name;
				}
			})?;
			read_string(c, 1, c.int(2) as usize)
		})
		.method("getWidth", &[], "int", |c| {
			Ok(Return::Int(i64::from(on_object(c, |o| o.layout.width)?)))
		})
		.method("getHeight", &[], "int", |c| {
			Ok(Return::Int(i64::from(on_object(c, |o| o.layout.height)?)))
		})
		.method("getOriginal", &[], "String", |c| {
			Ok(Return::Text(on_object(c, |o| o.original.clone())?))
		})
		.method("getUnformatted", &[], "String", |c| {
			Ok(Return::Text(on_object(c, |o| o.unformatted())?))
		})
		.method("isNullOrZeroLength", &[], "boolean", |c| {
			Ok(Return::Bool(on_object(c, |o| o.original.is_empty())?))
		})
		.method("calculateDimensions", &[], "void", |c| {
			on_object(c, |o| o.calculate(c.state))?;
			nothing()
		})
		.method("Clear", &[], "void", |c| {
			on_object(c, |o| {
				o.original.clear();
				o.parsed = Default::default();
				o.layout = Default::default();
			})?;
			nothing()
		})
		.method("getEnabled", &[], "boolean", |c| Ok(Return::Bool(on_object(c, |o| o.enabled)?)))
		.method("setEnabled", &[BOOLEAN], "void", |c| {
			on_object(c, |o| o.enabled = c.bool(0))?;
			nothing()
		})
		.method("getCustomTag", &[], "String", |c| {
			Ok(Return::Text(on_object(c, |o| o.custom_tag.clone())?))
		})
		.method("setCustomTag", &[TEXT], "void", |c| {
			let tag = c.text(0).unwrap_or_default().to_string();
			on_object(c, |o| o.custom_tag = tag)?;
			nothing()
		});
	draw_members(settings_members(object, font)).build()
}

/// `ReadString` with the string at argument `at`; a limit above 0 sets the characters a line holds before the string is read.
fn read_string(
	c: &Cx<'_, '_, ClientState>,
	at: usize,
	limit: usize,
) -> Result<Return, Exception> {
	let text = c.text(at).unwrap_or_default().to_string();
	on_object(c, |object| {
		if limit > 0 {
			object.settings.max_chars_per_line = limit;
		}
		object.read_string(c.state, &text);
	})?;
	nothing()
}

/// The members that set how the object reads and looks (F22, F23).
fn settings_members(
	object: StateClass<ClientState>,
	font: ParamType,
) -> StateClass<ClientState> {
	let flag =
		|object: StateClass<ClientState>, name: &str, set: fn(&mut RichTextSettings, bool)| {
			object.method(name, &[BOOLEAN], "void", move |c| {
				on_object(c, |o| set(&mut o.settings, c.bool(0)))?;
				nothing()
			})
		};
	let object = flag(object, "setAllowBBcode", |s, v| s.allow_bbcode = v);
	let object = flag(object, "setAllowImages", |s, v| s.allow_images = v);
	let object = flag(object, "setAllowChatIcons", |s, v| s.allow_chat_icons = v);
	let object = flag(object, "setAllowAnyImage", |s, v| s.allow_any_image = v);
	let object = flag(object, "setAllowColors", |s, v| s.allow_colours = v);
	let object = flag(object, "setAllowFonts", |s, v| s.allow_fonts = v);
	let object = flag(object, "setAllowLineBreaks", |s, v| s.allow_line_breaks = v);
	let object = flag(object, "setEqualizeLineHeights", |s, v| s.equalize_line_heights = v);
	object
		.method("setSettings", &[BOOLEAN; 6], "void", |c| {
			on_object(c, |o| {
				let s = &mut o.settings;
				(s.allow_bbcode, s.allow_images, s.allow_chat_icons) =
					(c.bool(0), c.bool(1), c.bool(2));
				(s.allow_colours, s.allow_fonts, s.equalize_line_heights) =
					(c.bool(3), c.bool(4), c.bool(5));
			})?;
			nothing()
		})
		.method("setDrawBackground", &[BOOLEAN], "void", |c| {
			on_object(c, |o| o.draw_background = c.bool(0))?;
			nothing()
		})
		.method("setDefaultFont", &[font], "void", |c| {
			let name = c.constant_text(0).unwrap_or_default();
			on_object(c, |o| o.settings.default_font = name)?;
			nothing()
		})
		.method("setMaxCharsPerLine", &[INT], "void", |c| {
			on_object(c, |o| o.settings.max_chars_per_line = c.int(0).max(0) as usize)?;
			nothing()
		})
		.method("setHorizontalAlign", &[TEXT], "void", |c| {
			let alignment = alignment_of(c.text(0).unwrap_or_default());
			on_object(c, |o| o.settings.alignment = alignment)?;
			nothing()
		})
		.method("setHorizontalAlign", &[class(ALIGN_CLASS)], "void", |c| {
			let alignment = alignment_of(&c.constant_text(0).unwrap_or_default());
			on_object(c, |o| o.settings.alignment = alignment)?;
			nothing()
		})
		.method("setValidFonts", &[ParamType::Array(Box::new(TEXT))], "void", |c| {
			let names = text_array(c, 0);
			on_object(c, |o| o.settings.valid_fonts = names)?;
			nothing()
		})
		.method("setValidImages", &[ParamType::Array(Box::new(TEXT))], "void", |c| {
			let names = text_array(c, 0);
			on_object(c, |o| o.settings.valid_images = names)?;
			nothing()
		})
		.method("setDefaultColors", &[INT, INT, INT], "void", |c| {
			on_object(c, |o| {
				o.settings.default_colour =
					[byte(c.float32(0)), byte(c.float32(1)), byte(c.float32(2))]
			})?;
			nothing()
		})
		.method("setDefaultColors", &[INT, INT, INT, INT], "void", |c| {
			on_object(c, |o| {
				o.settings.default_colour =
					[byte(c.float32(0)), byte(c.float32(1)), byte(c.float32(2))]
			})?;
			nothing()
		})
		.method("setDefaultColors", &[FLOAT, FLOAT, FLOAT], "void", |c| {
			on_object(c, |o| {
				o.settings.default_colour =
					[unit_byte(c.float32(0)), unit_byte(c.float32(1)), unit_byte(c.float32(2))]
			})?;
			nothing()
		})
		.method("setOutlineColors", &[FLOAT, FLOAT, FLOAT], "void", |c| {
			outline(
				c,
				[
					unit_byte(c.float32(0)),
					unit_byte(c.float32(1)),
					unit_byte(c.float32(2)),
					u8::MAX,
				],
			)
		})
		.method("setOutlineColors", &[FLOAT, FLOAT, FLOAT, FLOAT], "void", |c| {
			outline(
				c,
				[
					unit_byte(c.float32(0)),
					unit_byte(c.float32(1)),
					unit_byte(c.float32(2)),
					unit_byte(c.float32(3)),
				],
			)
		})
}

fn outline(
	c: &Cx<'_, '_, ClientState>,
	rgba: [u8; 4],
) -> Result<Return, Exception> {
	on_object(c, |o| o.settings.outline = rgba)?;
	nothing()
}

/// The texts of the array given as argument `index`.
fn text_array(
	c: &Cx<'_, '_, ClientState>,
	index: usize,
) -> Vec<String> {
	match c.call().args.get(index) {
		Some(pz_lua::Arg::Array(items)) => items
			.iter()
			.filter_map(|item| match item {
				pz_lua::Arg::Text(text) => Some(text.clone()),
				_ => None,
			})
			.collect(),
		_ => Vec::new(),
	}
}

/// `Draw` and `AddBatchedDraw` in their forms: a position, or an alignment, a position, a colour and a switch. The switch asks for the outline (the
/// stock's picture of objects drawn with it shows each text part in black first).
fn draw_members(object: StateClass<ClientState>) -> StateClass<ClientState> {
	let drawn = |object: StateClass<ClientState>, name: &str| {
		object
			.method(name, &[DOUBLE, DOUBLE], "void", |c| draw(c, 0, None, false))
			.method(name, &[DOUBLE, DOUBLE, BOOLEAN], "void", |c| draw(c, 0, None, c.bool(2)))
			.method(name, &[DOUBLE, DOUBLE, BOOLEAN, FLOAT], "void", |c| {
				draw(c, 0, Some(c.float(3)), c.bool(2))
			})
			.method(
				name,
				&[DOUBLE; 6].iter().cloned().chain([BOOLEAN]).collect::<Vec<_>>(),
				"void",
				|c| draw(c, 0, Some(c.float(5)), c.bool(6)),
			)
			.method(
				name,
				&[class(ALIGN_CLASS)]
					.into_iter()
					.chain([DOUBLE; 6])
					.chain([BOOLEAN])
					.collect::<Vec<_>>(),
				"void",
				|c| draw_aligned(c, Some(c.float(6)), c.bool(7)),
			)
	};
	let object = drawn(object, "Draw");
	drawn(object, "AddBatchedDraw").method(
		"DrawRaw",
		&[class(ALIGN_CLASS), DOUBLE, DOUBLE, FLOAT, FLOAT, FLOAT, FLOAT, BOOLEAN],
		"void",
		|c| draw_aligned(c, Some(c.float(6)), c.bool(7)),
	)
}

/// A draw at the position in arguments `at` and `at + 1`, in the object's own colour and alignment; the alpha is the one given or opaque.
fn draw(
	c: &Cx<'_, '_, ClientState>,
	at: usize,
	alpha: Option<f64>,
	outlined: bool,
) -> Result<Return, Exception> {
	let (x, y) = (c.float(at), c.float(at + 1));
	let quads = on_object(c, |o| {
		o.enabled.then(|| o.quads(c.state, x, y, alpha.unwrap_or(OPAQUE), outlined))
	})?;
	for quad in quads.unwrap_or_default() {
		c.state.frame.borrow_mut().push_quad(quad);
	}
	nothing()
}

/// A draw that names its alignment first.
fn draw_aligned(
	c: &Cx<'_, '_, ClientState>,
	alpha: Option<f64>,
	outlined: bool,
) -> Result<Return, Exception> {
	let alignment = alignment_of(&c.constant_text(0).unwrap_or_default());
	on_object(c, |o| o.settings.alignment = alignment)?;
	draw(c, 1, alpha, outlined)
}

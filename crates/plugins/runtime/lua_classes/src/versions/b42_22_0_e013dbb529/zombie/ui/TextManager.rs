//! The Lua class `zombie.ui.TextManager`: the fonts and the measuring of text. spec/ui/fonts-and-text.md F1, F3, F7 to F9, F15, F19, F20.
//!
//! A font is named by a value of the `UIFont` enumeration (`UIFont.Small`); a nil name means `Small`. The line height of a font is the one of its
//! loaded file (F8): it follows the language and the size level the fonts were built at. `MeasureFont` gives the fixed height of F9 for the fonts
//! that have one.

use std::rc::Rc;
use std::sync::Arc;

use pz_assets::LoadedFont;
use pz_lua::{ClassDef, ParamType, Return, Value};
use pz_ui::logic::draw::text_measure::{
	centre_y_offset, measure_height, measure_height_real, measure_width, measure_y_offset,
};
use pz_ui::logic::draw::text_wrap::wrap_text;
use pz_ui::logic::fonts::{DEFAULT_FONT, fixed_height};
use pz_ui::logic::rich_text::settings::RichTextSettings;

use crate::support::client::draw_string_members::with_string_members;
use crate::support::client::font_book::NORMAL_FONT_POINTS;
use crate::support::client::rich_text_object::RichTextObject;
use crate::support::client::state_class::{Cx, StateClass, object};
use crate::support::client::{ClientState, SharedClient};
use crate::support::host::Host;
use crate::support::params::{BOOLEAN, DOUBLE, INT, TEXT};

pub const LONG_NAME: &str = "zombie.ui.TextManager";
const CLASS_NAME: &str = "TextManager";
/// The class of the font objects `getFontFromEnum` returns.
pub const FONT_CLASS: &str = "AngelCodeFont";
/// The font names that have an object, in the order of the enumeration (F1); the object of a font names its place in this list.
pub const FONT_NAMES: [&str; 34] = [
	"Small",
	"Medium",
	"Large",
	"Massive",
	"MainMenu1",
	"MainMenu2",
	"Cred1",
	"Cred2",
	"NewSmall",
	"NewMedium",
	"NewLarge",
	"Code",
	"CodeSmall",
	"CodeMedium",
	"CodeLarge",
	"MediumNew",
	"AutoNormSmall",
	"AutoNormMedium",
	"AutoNormLarge",
	"Dialogue",
	"Intro",
	"Handwritten",
	"DebugConsole",
	"Title",
	"SdfRegular",
	"SdfBold",
	"SdfItalic",
	"SdfBoldItalic",
	"SdfOldRegular",
	"SdfOldBold",
	"SdfOldItalic",
	"SdfOldBoldItalic",
	"SdfRobertoSans",
	"SdfCaveat",
];

pub fn build(host: &Rc<Host>) -> ClassDef {
	build_over(host.client())
}

/// The fonts that are signed-distance-field fonts (F19).
const SDF_FONTS: [&str; 10] = [
	"SdfRegular",
	"SdfBold",
	"SdfItalic",
	"SdfBoldItalic",
	"SdfOldRegular",
	"SdfOldBold",
	"SdfOldItalic",
	"SdfOldBoldItalic",
	"SdfRobertoSans",
	"SdfCaveat",
];
/// The code font each value of the option `codeFontSize` chooses, and the one of a first start.
const CODE_FONTS: [(&str, &str); 3] =
	[("Small", "CodeSmall"), ("Medium", "CodeMedium"), ("Large", "CodeLarge")];
const DEFAULT_CODE_FONT_SIZE: &str = "Medium";
/// The class of the text objects.
const TEXT_OBJECT_CLASS: &str = "TextDrawObject";
/// The class that holds the `UIFont` values.
const UI_FONT_CLASS: &str = "UIFont";

/// Whether the font name is one of the signed-distance-field fonts.
pub fn is_sdf_font(name: &str) -> bool {
	SDF_FONTS.contains(&name)
}

/// The font a `UIFont` name stands for: `Small` for nil.
fn font_name_of(c: &Cx<'_, '_, ClientState>) -> String {
	c.constant_text(0).unwrap_or_else(|| DEFAULT_FONT.to_string())
}

/// Whether the font argument was given (nil measures as 0 for the heights, F8).
fn font_given(c: &Cx<'_, '_, ClientState>) -> bool {
	c.object_raw(0).is_some() || c.constant_text(0).is_some()
}

/// The loaded font the font argument names.
fn loaded_font_of(c: &Cx<'_, '_, ClientState>) -> Option<Arc<LoadedFont>> {
	c.state.fonts.borrow().font(&font_name_of(c))
}

/// The font and the text of a measuring call; none when either is missing (the measures answer 0).
fn font_and_text<'a>(c: &'a Cx<'_, '_, ClientState>) -> Option<(Arc<LoadedFont>, &'a str)> {
	if !font_given(c) {
		return None;
	}
	Some((loaded_font_of(c)?, c.text(1)?))
}

/// The place of the font object for a name: the first name of the enumeration that has the same loaded font, so names that share one font give
/// one object (F5).
fn font_place(
	state: &ClientState,
	name: &str,
) -> usize {
	let fonts = state.fonts.borrow();
	let wanted = fonts.font(name);
	let same = |other: &&str| match (&wanted, fonts.font(other)) {
		(Some(a), Some(b)) => Arc::ptr_eq(a, &b),
		_ => false,
	};
	FONT_NAMES.iter().position(same).unwrap_or(0)
}

/// The font object of a place in the enumeration (the named fonts), or past it of a normal font (F20): the loaded font behind it.
pub fn font_of_object(
	state: &ClientState,
	raw: u64,
) -> Option<Arc<LoadedFont>> {
	let raw = raw as usize;
	match FONT_NAMES.get(raw) {
		Some(name) => state.fonts.borrow().font(name),
		None => {
			let points = (raw - FONT_NAMES.len()) as u32 + NORMAL_FONT_POINTS.start();
			state.fonts.borrow().normal_font(points)
		}
	}
}

/// A measure of a string that is 0 when the font or the text is missing.
fn measure(
	c: &Cx<'_, '_, ClientState>,
	rule: fn(&LoadedFont, &str) -> i32,
) -> Result<Return, pz_lua::Exception> {
	let value = font_and_text(c).map_or(0, |(font, text)| rule(&font, text));
	Ok(Return::Int(i64::from(value)))
}

/// A `UIFont` value by its name, for the lists and answers that hand fonts to the Lua.
fn ui_font_value(
	c: &Cx<'_, '_, ClientState>,
	name: &str,
) -> Value {
	let Ok(class) = c.lua().globals().get_str(UI_FONT_CLASS) else {
		return Value::text(name);
	};
	c.lua().index_get(&class, &Value::text(name)).unwrap_or_else(|_| Value::text(name))
}

/// The class over the client state of one VM.
pub fn build_over(client: &SharedClient) -> ClassDef {
	let font = ParamType::Class(UI_FONT_CLASS.to_string());
	let class = StateClass::<ClientState>::new(client, CLASS_NAME, LONG_NAME)
		.method("getFontHeight", std::slice::from_ref(&font), "int", |c| {
			let height = loaded_font_of(c).map_or(0, |font| font.font.line_height());
			Ok(Return::Int(i64::from(height)))
		})
		.method("MeasureFont", std::slice::from_ref(&font), "int", |c| {
			let name = font_name_of(c);
			let height = match fixed_height(&name) {
				Some(fixed) => i64::from(fixed),
				None => i64::from(loaded_font_of(c).map_or(0, |font| font.font.line_height())),
			};
			Ok(Return::Int(height))
		})
		.method("MeasureStringX", &[font.clone(), TEXT], "int", |c| {
			let width = match (c.text(1), loaded_font_of(c)) {
				(Some(text), Some(font)) => measure_width(&font, text),
				_ => 0,
			};
			Ok(Return::Int(i64::from(width)))
		})
		.method("MeasureStringY", &[font.clone(), TEXT], "int", |c| measure(c, measure_height))
		.method("MeasureStringYReal", &[font.clone(), TEXT], "int", |c| {
			measure(c, measure_height_real)
		})
		.method("MeasureStringYOffset", &[font.clone(), TEXT], "int", |c| {
			measure(c, measure_y_offset)
		})
		.method("CentreStringYOffset", &[font.clone(), TEXT], "int", |c| {
			measure(c, centre_y_offset)
		})
		.method("WrapText", &[font.clone(), TEXT, INT], "String", |c| wrapped(c, -1, ""))
		.method("WrapText", &[font.clone(), TEXT, INT, INT, TEXT], "String", |c| {
			wrapped(c, c.int(3) as i32, c.text(4).unwrap_or_default())
		})
		.method("getFontFromEnum", std::slice::from_ref(&font), "AngelCodeFont", |c| {
			Ok(object(FONT_CLASS, font_place(c.state, &font_name_of(c)) as u64))
		})
		.method("getNormalFromFontSize", &[INT], "AngelCodeFont", |c| {
			let points = c.int(0).max(0) as u32;
			let known = NORMAL_FONT_POINTS.contains(&points)
				&& c.state.fonts.borrow().normal_font(points).is_some();
			let raw = FONT_NAMES.len() as u64
				+ u64::from(points.saturating_sub(*NORMAL_FONT_POINTS.start()));
			Ok(if known {
				object(FONT_CLASS, raw)
			} else {
				Return::Null
			})
		})
		.method("isSdf", std::slice::from_ref(&font), "boolean", |c| {
			Ok(Return::Bool(is_sdf_font(&font_name_of(c))))
		})
		.method("isUsingNonEnglishFonts", &[], "boolean", |c| {
			Ok(Return::Bool(c.state.fonts.borrow().uses_non_english_fonts()))
		})
		.method("isAnyFontLoading", &[], "boolean", |_| Ok(Return::Bool(false)))
		// The font of the option `codeFontSize` (small, medium or large) among the code fonts.
		// pzr:dev D188 the code font follows the option's first-start value (Medium) at the menu; the stock follows the option as it is stored
		.method("getCurrentCodeFont", &[], "UIFont", |c| {
			let name = CODE_FONTS
				.iter()
				.find(|(size, _)| *size == DEFAULT_CODE_FONT_SIZE)
				.map_or("CodeMedium", |(_, font)| font);
			Ok(Return::Value(ui_font_value(c, name)))
		})
		.method("GetDrawTextObject", &[TEXT, INT, BOOLEAN], "TextDrawObject", |c| {
			let settings = RichTextSettings {
				allow_bbcode: c.bool(2),
				max_chars_per_line: c.int(1).max(0) as usize,
				..RichTextSettings::default()
			};
			let mut object = RichTextObject::new(settings);
			object.read_string(c.state, c.text(0).unwrap_or_default());
			Ok(c.state.rich_texts.make(TEXT_OBJECT_CLASS, object))
		})
		.method(
			"DrawTextObject",
			&[DOUBLE, DOUBLE, ParamType::Class(TEXT_OBJECT_CLASS.to_string())],
			"void",
			|c| {
				let (x, y) = (c.float(0), c.float(1));
				let raw = c
					.object_raw(2)
					.ok_or_else(|| pz_lua::Exception("the argument is not a text object".into()))?;
				let quads = c
					.state
					.rich_texts
					.with_raw(c.lua(), raw, |object| object.quads(c.state, x, y, 1.0, false));
				for quad in quads.unwrap_or_default() {
					c.state.frame.borrow_mut().push_quad(quad);
				}
				Ok(Return::Void)
			},
		)
		.method("getAllFonts", &[ParamType::Class("ArrayList".to_string())], "ArrayList", |c| {
			let mut names: Vec<&str> = FONT_NAMES.to_vec();
			names.sort_by_key(|name| name.to_ascii_lowercase());
			let values: Vec<Value> = names.iter().map(|name| ui_font_value(c, name)).collect();
			let Some(list) = c.object_raw(0) else {
				return Ok(Return::Null);
			};
			c.state.lists.with_raw(c.lua(), list, |held| held.extend(values));
			Ok(object("ArrayList", list))
		});
	with_string_members(class).build()
}

/// `WrapText` for the font and string of the call, with a line limit and suffix (F15).
fn wrapped(
	c: &Cx<'_, '_, ClientState>,
	max_lines: i32,
	suffix: &str,
) -> Result<Return, pz_lua::Exception> {
	let Some((font, text)) = font_and_text(c) else {
		return Ok(Return::Null);
	};
	Ok(Return::Text(wrap_text(&font, text, c.int(2) as i32, max_lines, suffix)))
}

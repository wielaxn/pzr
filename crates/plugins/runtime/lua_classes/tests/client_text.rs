//! The text, colour and texture classes of step U3 through Lua, over an invented install: the translations and the language list, the colours, the
//! text manager with an invented font, the text object, the clamps and the engine's own textures (spec/data/translations.md, spec/ui/fonts-and-text.md,
//! textures.md). Needs no game files: the install is made here.

mod support;

use std::fs;
use std::path::Path;
use std::sync::Arc;

use pz_assets::InterfaceTextures;
use pz_lua_classes::support::client::font_book::FontBook;
use pz_lua_classes::support::client::text_book::TextBook;
use support::{Fixture, fixture, scratch};

const TRANSLATE: &str = "media/lua/shared/Translate";

fn write(
	root: &Path,
	relative: &str,
	text: &str,
) {
	let path = root.join(relative);
	fs::create_dir_all(path.parent().unwrap()).unwrap();
	fs::write(path, text).unwrap();
}

/// A file that starts like a PNG of the given size: enough for the textures to know its size.
fn write_png_header(
	path: &Path,
	width: i32,
	height: i32,
) {
	let mut bytes = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 13];
	bytes.extend_from_slice(b"IHDR");
	bytes.extend_from_slice(&width.to_be_bytes());
	bytes.extend_from_slice(&height.to_be_bytes());
	fs::create_dir_all(path.parent().unwrap()).unwrap();
	fs::write(path, bytes).unwrap();
}

/// An install with English and French text: `UI_hello` in both, `UI_english_only` and `UI_args` in English, `UI_empty` empty in French.
fn translated_install(name: &str) -> std::path::PathBuf {
	let install = scratch(name);
	write(
		&install,
		&format!("{TRANSLATE}/EN/language.json"),
		r#"{"language_name": "English", "version": "1"}"#,
	);
	write(
		&install,
		&format!("{TRANSLATE}/FR/language.json"),
		r#"{"language_name": "Francais", "version": "1", "azerty": "true"}"#,
	);
	write(
		&install,
		&format!("{TRANSLATE}/EN/UI.json"),
		r#"{"UI_hello": "Hello", "UI_english_only": "Only English", "UI_args": "%1 and %2", "UI_empty": "Not empty"}"#,
	);
	write(
		&install,
		&format!("{TRANSLATE}/FR/UI.json"),
		r#"{"UI_hello": "Bonjour", "UI_empty": ""}"#,
	);
	install
}

fn with_language(
	f: &Fixture,
	install: &Path,
	option: &str,
) {
	*f.client().texts.borrow_mut() = TextBook::read_install(install, option);
	f.client().options.borrow_mut().change("language", option).expect("a language text");
}

#[test]
fn the_texts_are_those_of_the_language_the_option_names_over_english() {
	let install = translated_install("l10n");
	let f = fixture();
	with_language(&f, &install, "fr");
	assert_eq!(f.text("return Translator.getText('UI_hello')"), "Bonjour");
	assert_eq!(f.text("return Translator.getText('UI_english_only')"), "Only English");
	assert_eq!(f.text("return Translator.getText('UI_empty')"), "Not empty");
	assert_eq!(f.text("return Translator.getText('UI_missing_key')"), "UI_missing_key");
	assert_eq!(f.text("return tostring(Translator.getTextOrNull('UI_missing_key'))"), "nil");
	assert_eq!(f.text("return Translator.getText('UI_args', 5, 2.5)"), "5 and 2.5");
	assert_eq!(f.text("return getCore():getOptionLanguageName()"), "fr");
}

#[test]
fn the_language_objects_name_the_folders_and_english_comes_first() {
	let install = translated_install("languages");
	let f = fixture();
	with_language(&f, &install, "FR");
	assert_eq!(f.number("return Translator.getAvailableLanguage():size()"), 2.0);
	assert_eq!(f.text("return Translator.getAvailableLanguage():get(0):name()"), "EN");
	assert_eq!(
		f.text("local l = Translator.getLanguage() return l:name() .. l:text()"),
		"FRFrancais"
	);
	assert_eq!(f.text("return tostring(Translator.getLanguage():isAzerty())"), "true");
	assert_eq!(f.text("return tostring(Translator.getDefaultLanguage():base())"), "nil");
}

#[test]
fn setting_the_language_object_leaves_the_texts_until_the_files_are_loaded_again() {
	let install = translated_install("switch");
	let f = fixture();
	with_language(&f, &install, "FR");
	f.run("Translator.setLanguage(Translator.getDefaultLanguage())");
	assert_eq!(f.text("return Translator.getLanguage():name()"), "EN");
	assert_eq!(f.text("return Translator.getText('UI_hello')"), "Bonjour");
	f.run("getCore():setOptionLanguageName('EN') Translator.loadFiles()");
	assert_eq!(f.text("return Translator.getText('UI_hello')"), "Hello");
}

#[test]
fn a_language_the_install_lacks_gives_english() {
	let install = translated_install("unknown");
	let f = fixture();
	with_language(&f, &install, "xx");
	assert_eq!(f.text("return Translator.getLanguage():name()"), "EN");
	assert_eq!(f.text("return Translator.getText('UI_hello')"), "Hello");
}

#[test]
fn a_colour_made_by_the_lua_keeps_four_numbers_and_the_four_number_form_clamps() {
	let f = fixture();
	let channels = |source: &str| {
		f.text(&format!("local c = {source} return c:getRedFloat() .. ' ' .. c:getGreenFloat() .. ' ' .. c:getBlueFloat() .. ' ' .. c:getAlphaFloat()"))
	};
	assert_eq!(channels("Color.new(0.5, 0.25, 1.5, 2.0)"), "0.5 0.25 1 1");
	assert_eq!(channels("Color.new(0.5, 0.25, 1.5)"), "0.5 0.25 1.5 1");
	assert_eq!(channels("Color.new(-1, 0.5, 0.5, -1)"), "0 0.5 0.5 0");
	assert_eq!(channels("Color.new(255, 128, 0, 255)"), "1 1 0 1");
}

#[test]
fn an_immutable_colour_can_be_made_from_three_or_four_numbers_and_keeps_them() {
	let f = fixture();
	let channels = |source: &str| {
		f.text(&format!("local c = {source} return c:getRedFloat() .. ' ' .. c:getGreenFloat() .. ' ' .. c:getBlueFloat()"))
	};
	assert_eq!(channels("ImmutableColor.new(0.75, 0.25, 0.5, 1.0)"), "0.75 0.25 0.5");
	assert_eq!(channels("ImmutableColor.new(0.125, 0.5, 0.375)"), "0.125 0.5 0.375");
}

#[test]
fn a_colour_interpolates_into_a_third_without_clamping_and_can_be_set() {
	let f = fixture();
	assert_eq!(
		f.text("local a, d = Color.new(0.2, 0.4, 0.6, 0.8), Color.new(0, 0, 0, 0) a:interp(Color.new(1, 0, 0, 0), 2.0, d) return string.format('%.2f %.2f', d:getRedFloat(), d:getAlphaFloat())"),
		"1.80 -0.80"
	);
	assert_eq!(f.text("local c = Color.new(0, 0, 0, 1) c:set(0.1, 0.2, 0.3, 0.4) return string.format('%.1f %.1f', c:getBlueFloat(), c:getAlphaFloat())"), "0.3 0.4");
	let info = "local c = ColorInfo.new(0.1, 0.2, 0.3, 0.4) c:setRGB(2, -1, 0.5) return string.format('%.1f %.1f %.1f %.1f', c:getR(), c:getG(), c:getB(), c:getA())";
	assert_eq!(f.text(info), "2.0 -1.0 0.5 0.4");
	assert_eq!(
		f.text(
			"return string.format('%.1f', ColorInfo.new(0.1, 0.2, 0.3, 0.4):toColor():getAlphaFloat())"
		),
		"0.4"
	);
}

#[test]
fn the_named_colours_come_from_the_colour_table() {
	let f = fixture();
	assert_eq!(f.text("local c = Colors.GetColorByName('Silver') return string.format('%.3f %.0f', c:getRedFloat(), c:getAlphaFloat())"), "0.753 1");
	assert_eq!(
		f.text(
			"return tostring(Colors.ColorExists('Silver')) .. tostring(Colors.ColorExists('NoSuchColorZz'))"
		),
		"truefalse"
	);
	assert_eq!(f.text("return tostring(Colors.GetColorByName('NoSuchColorZz'))"), "nil");
	assert_eq!(f.number("return Colors.GetColorNames():size()"), 144.0);
	assert_eq!(f.number("return Colors.GetColorsCount()"), 142.0);
	assert_eq!(f.text("return Colors.GetColorNameFromIndex(0)"), "UI_Background");
	assert_eq!(f.text("return Colors.CB_GetColorNames():get(0)"), "SherwoodGreen");
}

#[test]
fn the_clamps_limit_to_the_range() {
	let f = fixture();
	assert_eq!(f.number("return PZMath.clampFloat(5, 0, 1)"), 1.0);
	assert_eq!(f.number("return PZMath.clampFloat(-5, 0, 1)"), 0.0);
	assert_eq!(f.number("return PZMath.clampFloat(0.5, 0, 1)"), 0.5);
	assert_eq!(f.number("return PZMath.clamp_01(1.5)"), 1.0);
	assert_eq!(f.number("return PZMath.clamp_01(0.25)"), 0.25);
}

#[test]
fn the_engines_white_texture_is_a_solid_square_named_white() {
	let install = scratch("white");
	let f = fixture();
	f.client()
		.textures
		.borrow_mut()
		.use_install(Arc::new(InterfaceTextures::read_install(&install)));
	assert_eq!(
		f.text(
			"local t = Texture.getWhite() return t:getWidth() .. 'x' .. t:getHeight() .. ' ' .. t:getName()"
		),
		"32x32 white"
	);
	assert_eq!(f.text("return tostring(Texture.getWhite():isSolid())"), "true");
	assert_eq!(f.text("return tostring(getTexture('white.png') == Texture.getWhite())"), "true");
	assert_eq!(
		f.text("return tostring(getTexture('media/ui/white.png') == getTexture('white'))"),
		"true"
	);
	assert_eq!(
		f.text("local t = getTexture('black') return t:getWidth() .. ' ' .. tostring(t:isSolid())"),
		"32 true"
	);
}

/// A font of two letters (`a`: advance 5, drawn 4, y offset 2; `b`: advance 6, drawn 5, y offset 3) and the space (advance 3), height 8 each: line
/// height 11; `b` after `a` kerns by -1.
const FONT_FILE: &str = "info face=\"t\" size=8\ncommon lineHeight=99 base=7 scaleW=64 scaleH=64 pages=1\npage id=0 file=\"tiny.png\"\nchars count=3\n\
char id=97 x=0 y=0 width=4 height=8 xoffset=0 yoffset=2 xadvance=5 page=0 chnl=15\n\
char id=98 x=0 y=0 width=5 height=8 xoffset=0 yoffset=3 xadvance=6 page=0 chnl=15\n\
char id=32 x=0 y=0 width=1 height=8 xoffset=0 yoffset=20 xadvance=3 page=0 chnl=15\n\
kernings count=1\nkerning first=97 second=98 amount=-1\n";

fn with_tiny_fonts(f: &Fixture) {
	let install = scratch("fonts");
	write(
		&install,
		"media/fonts/EN/fonts.txt",
		"VERSION = 1,\n\nfont Small\n{\n    fnt = tiny.fnt,\n}\n\nfont SdfBold\n{\n    fnt = tiny.fnt,\n    type = sdf,\n}\n",
	);
	write(&install, "media/fonts/tiny.fnt", FONT_FILE);
	write_png_header(&install.join("media/fonts/tiny.png"), 64, 64);
	let textures = Arc::new(InterfaceTextures::read_install(&install));
	f.client().fonts.replace(FontBook::read_install(&install, &textures, "EN", 1, false, false));
	f.client().textures.borrow_mut().use_install(textures);
}

#[test]
fn the_text_manager_measures_with_the_glyphs_of_the_loaded_font() {
	let f = fixture();
	with_tiny_fonts(&f);
	// The line height is the font's own measure (11), not the file's header (99) and not a table.
	assert_eq!(f.number("return getTextManager():getFontHeight(nil)"), 11.0);
	assert_eq!(f.number("return getTextManager():MeasureFont(nil)"), 10.0);
	assert_eq!(f.number("return getTextManager():MeasureStringX(nil, 'ab')"), 9.0);
	assert_eq!(f.number("return getTextManager():MeasureStringX(nil, nil)"), 0.0);
	let font = "local font = getTextManager():getFontFromEnum(nil) ";
	assert_eq!(f.number(&format!("{font} return font:getLineHeight()")), 11.0);
	assert_eq!(f.number(&format!("{font} return font:getWidth('ab')")), 9.0);
	assert_eq!(f.number(&format!("{font} return font:getHeight('a\\nb')")), 22.0);
}

#[test]
fn a_font_that_is_a_distance_field_font_says_so() {
	let f = fixture();
	with_tiny_fonts(&f);
	assert_eq!(f.text("local tm = getTextManager() return tostring(tm:isUsingNonEnglishFonts()) .. tostring(tm:isAnyFontLoading())"), "falsefalse");
}

#[test]
fn a_text_object_reads_its_tags_and_measures_its_lines() {
	let f = fixture();
	with_tiny_fonts(&f);
	let object = "local o = TextDrawObject.new(255, 255, 255, true, true, true, true, true, false) o:setDefaultFont(nil) ";
	assert_eq!(f.text(&format!("{object} o:ReadString('[col=1,2,3]ab[/] a') return o:getUnformatted() .. '|' .. o:getWidth() .. '|' .. o:getHeight()")), "ab a|16|11");
	assert_eq!(
		f.text(&format!("{object} o:ReadString('[col=300,0,0]ab[/]') return o:getUnformatted()")),
		"[col=300,0,0]ab[/]"
	);
	assert_eq!(
		f.text(&format!(
			"{object} o:ReadString('a[br/]b') return o:getUnformatted() .. '|' .. o:getHeight()"
		)),
		"ab|22"
	);
	assert_eq!(
		f.text(&format!(
			"{object} o:setMaxCharsPerLine(3) o:ReadString('aa bb cc') return o:getHeight() .. ''"
		)),
		"33"
	);
}

#[test]
fn a_text_object_draws_glyph_quads_in_its_alignment() {
	let f = fixture();
	with_tiny_fonts(&f);
	f.run("local o = TextDrawObject.new(255, 255, 255, true, true, true, true, true, false) o:setDefaultFont(nil) o:ReadString('ab') o:setHorizontalAlign('left') o:Draw(10, 20)");
	assert_eq!(f.client().frame.borrow().quad_count(), 2);
}

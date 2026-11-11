//! The text step of the interface (U3) with the real install, through the client role of the Lua host: the texts of the language the option names
//! (English and French), the text manager's measures and wrapping with the font files, the colours the menu reads and the text object
//! (spec/data/translations.md, spec/ui/fonts-and-text.md, textures.md).
//! Needs the install named in `.local/config.toml` and the API list; without them the tests say so and pass.

use pz_lua_api::{ClientStart, DEFAULT_SURFACE_LIST, LuaHost};
use pz_probe_kit::config::{oracle_install, repo_root};

fn booted(language: &str) -> Option<LuaHost> {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install in .local/config.toml");
		return None;
	};
	if !repo_root().join(DEFAULT_SURFACE_LIST).is_file() {
		eprintln!("skipped: no API list at {DEFAULT_SURFACE_LIST} (tools/gen_lua_api)");
		return None;
	}
	let mut start = ClientStart::default();
	start.set_option("language", language).expect("a language");
	Some(LuaHost::boot_client(&install, None, &start).expect("the client boots"))
}

fn text(
	host: &LuaHost,
	chunk: &str,
) -> String {
	host.lua().eval(chunk, "=t").expect("runs")[0].as_text().expect("a text")
}

fn number(
	host: &LuaHost,
	chunk: &str,
) -> f64 {
	host.lua().eval(chunk, "=n").expect("runs")[0].as_number().expect("a number")
}

#[test]
fn the_menu_texts_are_english_by_default_and_french_when_the_option_says_so() {
	let Some(english) = booted("EN") else {
		return;
	};
	assert_eq!(text(&english, "return getText('UI_mainscreen_tutorial')"), "TUTORIAL");
	assert_eq!(text(&english, "return getText('UI_mainscreen_exit')"), "QUIT");
	assert_eq!(text(&english, "return getCore():getOptionLanguageName()"), "EN");
	let french = booted("fr").expect("the same install boots again");
	assert_eq!(text(&french, "return getText('UI_mainscreen_exit')"), "QUITTER");
	assert_eq!(text(&french, "return Translator.getLanguage():name()"), "FR");
	assert_eq!(text(&french, "return Translator.getLanguage():text()"), "Français");
	// The perk names follow the language (spec/data/translations.md L6: `Axe` in English, `Hache` in French).
	assert_eq!(text(&english, "return PerkFactory.getPerkName(Perks.Axe)"), "Axe");
	assert_eq!(text(&french, "return PerkFactory.getPerkName(Perks.Axe)"), "Hache");
	// A key the French file leaves empty or lacks shows the English text.
	assert_ne!(text(&french, "return getText('UI_mainscreen_option')"), "UI_mainscreen_option");
}

#[test]
fn the_language_list_has_the_install_languages_with_english_first() {
	let Some(host) = booted("EN") else {
		return;
	};
	assert_eq!(number(&host, "return Translator.getAvailableLanguage():size()"), 29.0);
	assert_eq!(text(&host, "return Translator.getAvailableLanguage():get(0):name()"), "EN");
	assert_eq!(text(&host, "return tostring(Translator.getAzertyMap():get(0))"), "FR");
	assert_eq!(text(&host, "return Translator.getDefaultLanguage():text()"), "English");
}

#[test]
fn the_language_changes_with_the_files_loaded_again() {
	let Some(host) = booted("EN") else {
		return;
	};
	host.lua()
		.exec("getCore():setOptionLanguageName('DE') Translator.loadFiles()", "=switch")
		.expect("runs");
	assert_eq!(text(&host, "return Translator.getLanguage():name()"), "DE");
	assert_eq!(text(&host, "return getText('UI_mainscreen_exit')"), "BEENDEN");
}

#[test]
fn the_text_manager_wraps_and_measures_the_extents_of_the_real_small_font() {
	let Some(host) = booted("EN") else {
		return;
	};
	let wrapped = text(
		&host,
		"return getTextManager():WrapText(UIFont.Small, 'one two three four five six', 60)",
	);
	assert!(wrapped.contains('\n'), "{wrapped}");
	assert!(wrapped.lines().all(|line| line.len() < 14), "{wrapped}");
	// F8: the sentinels of a string with no glyph to draw, and the centre of the empty string in the Small font (line height 16).
	assert_eq!(
		number(&host, "return getTextManager():MeasureStringYReal(UIFont.Small, '')"),
		-1_000_000.0
	);
	assert_eq!(
		number(&host, "return getTextManager():MeasureStringYOffset(UIFont.Small, ' ')"),
		1_000_000.0
	);
	assert_eq!(
		number(&host, "return getTextManager():CentreStringYOffset(UIFont.Small, '')"),
		499_992.0
	);
	assert_eq!(text(&host, "return tostring(getTextManager():getCurrentCodeFont())"), "CodeMedium");
	assert_eq!(text(&host, "return tostring(getTextManager():isSdf(UIFont.SdfBold))"), "true");
	assert_eq!(text(&host, "return tostring(getTextManager():isSdf(UIFont.Small))"), "false");
	assert_eq!(
		number(&host, "return getTextManager():getNormalFromFontSize(14):getLineHeight()"),
		18.0
	);
}

#[test]
fn the_fonts_are_built_at_the_first_window_and_the_height_stays_when_the_window_grows() {
	let Some(host) = booted("EN") else {
		return;
	};
	assert_eq!(number(&host, "return getTextManager():getFontHeight(UIFont.Small)"), 16.0);
	host.client().screen.set((1920, 1080));
	// The size level the options report follows the window; the fonts were built before and do not change (F6, F16).
	assert_eq!(number(&host, "return getCore():getOptionFontSizeReal()"), 2.0);
	assert_eq!(number(&host, "return getTextManager():getFontHeight(UIFont.Small)"), 16.0);
}

#[test]
fn the_colour_table_gives_the_colours_the_menu_reads() {
	let Some(host) = booted("EN") else {
		return;
	};
	assert_eq!(number(&host, "return Colors.GetColorByName('White'):getAlphaFloat()"), 1.0);
	assert_eq!(number(&host, "return Colors.GetColorsCount()"), 142.0);
}

#[test]
fn the_dedicated_servers_text_answers_every_key_with_itself() {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install in .local/config.toml");
		return;
	};
	if !repo_root().join(DEFAULT_SURFACE_LIST).is_file() {
		eprintln!("skipped: no API list");
		return;
	}
	let host = LuaHost::boot(&install, None).expect("the server role boots");
	assert_eq!(text(&host, "return getText('UI_mainscreen_tutorial')"), "UI_mainscreen_tutorial");
}

/// The clock's multiplier at the menu is 0.8 at 60 frames a second (oracle run `u3clock-20261111T064856Z-c64233`), so the logo, which starts with alpha 0 and gains 0.002 a frame,
/// is a grey of 186 of 255 after 365 frames (the stock's picture of its menu was taken that many frames after the menu began).
#[test]
fn the_logo_fades_in_at_the_speed_of_the_menu_clock() {
	let Some(host) = booted("EN") else {
		return;
	};
	let frame_ms = 1000.0 / 60.0;
	for step in 0..365 {
		host.run_menu_frame(1000.0 + f64::from(step) * frame_ms).expect("a frame runs");
	}
	assert!((number(&host, "return getGameTime():getMultiplier()") - 0.8).abs() < 1e-3);
	assert!((number(&host, "return getGameTime():getThirtyFPSMultiplier()") - 0.5).abs() < 1e-3);
	let frame = host.take_frame();
	let logo: Vec<i32> = frame
		.items
		.iter()
		.filter_map(|item| match item {
			pz_ui::DrawItem::Quad(quad) => Some(quad),
			pz_ui::DrawItem::Clip(_) => None,
		})
		.filter(|quad| (quad.corners[2][0] - quad.corners[0][0] - 385.0).abs() < 1.0)
		.map(|quad| i32::from(quad.colour[3]))
		.collect::<Vec<_>>();
	assert!(!logo.is_empty(), "the logo is drawn");
	assert!(
		logo.iter().any(|alpha| (alpha - 186).abs() <= 2),
		"the logo's alpha bytes are {logo:?}"
	);
}

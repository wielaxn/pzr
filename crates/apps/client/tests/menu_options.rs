//! The options of the stock's file that the menu reads (the language and the fonts) reach the interface Lua: `--set option.language=FR` gives a menu in
//! French and a menu with fonts of that language's list (interface step U3). Skipped with a message when the install or the API list is missing.

use pz_client::menu::lua_menu::{LuaMenu, MenuOptions};
use pz_core::local_config::{oracle_install, repo_root};
use pz_options::ClientOptionsStore;
use pz_render_window::menu_window::MenuFrames;

const FRAME_MS: f64 = 1000.0 / 60.0;
const SIZE: (u32, u32) = (1280, 720);

#[test]
fn the_option_language_of_the_command_line_reaches_the_menu() {
	let mut store = ClientOptionsStore::defaults();
	store
		.apply_overrides(&[("language".to_owned(), "FR".to_owned())])
		.expect("the option is known");
	let options = MenuOptions::from_store(&store, None);
	assert_eq!(options.language(), "FR");
	assert_eq!(options.font_size(), 6);
	assert!(!options.dyslexic_font());
}

#[test]
fn a_menu_in_french_runs_frames_without_a_callback_error_and_differs_from_english() {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install in .local/config.toml");
		return;
	};
	if !repo_root().join(".local/lua-api/surface.txt").is_file() {
		eprintln!("skipped: no .local/lua-api/surface.txt");
		return;
	}
	let draw = |language: &str| {
		let mut store = MenuOptions::default().store;
		store.set("language", language).expect("a language");
		let options = MenuOptions::from_store(&store, None);
		let mut menu = LuaMenu::boot(&install, SIZE, &options).expect("the client Lua boots");
		let mut frame = pz_render_ui::UiFrame::default();
		for step in 1..=30 {
			frame = menu.frame(f64::from(step) * FRAME_MS, SIZE).expect("a menu frame runs");
		}
		assert!(menu.callback_errors().is_empty(), "{:?}", menu.callback_errors());
		frame
	};
	let english = draw("EN");
	let french = draw("FR");
	assert!(french.quad_count() > 100);
	assert_ne!(english.quad_count(), french.quad_count(), "the French words have other glyphs");
}

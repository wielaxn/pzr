//! How the normal start is set up from the command line: the options the menu boots with. The window run (`main.rs`) and the replay (`record::replay`) make them the same way.

use pz_lua_api::{CLOSE_FAILED_CLIPS, SKIP_NEW_GAME_INTRO_WAIT, random_seed_from};
use pz_render_window::logic::engine_settings::{client_settings, render_rules};

use crate::args::ClientRun;
use crate::menu::lua_menu::{MenuOptions, start_window_asked};

/// The options the menu of `client` boots with; `display_modes` are the video modes the options screens list (those of the display, or the ones a recording kept).
pub fn menu_options(
	client: &ClientRun,
	display_modes: Vec<(u32, u32)>,
) -> Result<MenuOptions, String> {
	let rules = render_rules(&client.window)?;
	let settings = client_settings(&client.window)?;
	Ok(MenuOptions::from_store(&client.options.client, client.cache_dir.clone())
		.with_fallback_glyph_font(rules.fallback_glyph_font)
		.with_close_failed_clips(settings.switches.value(CLOSE_FAILED_CLIPS).unwrap_or(false))
		.with_skip_new_game_intro_wait(settings.switches.value(SKIP_NEW_GAME_INTRO_WAIT).unwrap_or(false))
		.with_display_modes(display_modes)
		.with_start_window(start_window_asked(&client.options.client, client.window.size))
		.with_random_seed(random_seed_from(&settings.numbers))
		.with_debug_mode(client.debug_mode)
		.with_command_line_settings(&client.window.settings))
}

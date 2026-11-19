//! The client program: with no command the stock's start (logo, terms, main menu); our own commands stand behind the word `pzr` (`pz-client pzr --help`); see `docs/dev/running-the-client.md`.

use std::path::PathBuf;
use std::process::ExitCode;

use pz_audio::credit_lines;
use pz_client::args::{Args, Job};
use pz_client::logic::mode::Mode;
use pz_client::menu::lua_menu::{LuaMenu, MenuOptions, start_window_asked};
use pz_client::play::script_run::{read_script, run_script, start_scripted};
use pz_client::play::start;
use pz_engine_settings::list_settings_text;
use pz_lua_api::{
	CLOSE_FAILED_CLIPS, InterfaceAudio, SKIP_NEW_GAME_INTRO_WAIT, random_seed_from,
};
use pz_options::SoundOptions;
use pz_render_window::logic::engine_settings::{client_settings, render_rules};
use pz_render_window::logic::summary::write_report;
use pz_render_window::menu_window::run_menu;
use pz_render_window::run::run;

/// The environment variable that names a harness's Lua driver for the menu (`MenuOptions::driver_script`).
// pzr:dev D274 a harness can drive the menu's screens and a game with a Lua file named by PZR_MENU_DRIVER; the stock has no such hook, its harness drives the game with a mod
const MENU_DRIVER_VARIABLE: &str = "PZR_MENU_DRIVER";

fn main() -> ExitCode {
	pz_allocator::tune_at_start();
	let args = Args::parse();
	match args.job() {
		Job::Credits => {
			credit_lines().iter().for_each(|line| println!("{line}"));
			return ExitCode::SUCCESS;
		}
		Job::ListSettings => return print_settings(&args),
		Job::ModuleCommand => {
			return match args.module_command() {
				Some(command) => pz_modules::cli::run_command(command, "pz-client"),
				None => ExitCode::from(2),
			};
		}
		Job::Window => {}
	}
	let client = match args.into_run() {
		Ok(client) => client,
		Err(message) => {
			eprintln!("pz-client: {message}");
			return ExitCode::from(2);
		}
	};
	if let Some(path) = client.input_script.clone() {
		if client.window.capture.is_none() && client.window.frames == 0 {
			return play_script(&client, &path);
		}
		return show_script(&client, &path);
	}
	if client.mode == Mode::Menu {
		return show_menu(&client);
	}
	if cfg!(debug_assertions) {
		eprintln!(
			"WARNING: this is a debug build (cargo run without --release): it is much slower than the release build"
		);
	}
	let result = run(&client.window, |at| start(&client, at))
		.and_then(|summary| write_report(&client.window, &summary));
	match result {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("pz-client: {message}");
			ExitCode::FAILURE
		}
	}
}

/// `pzr settings list`: the stock's options with the files they come from, then every setting of the engine, from the one registry.
fn print_settings(args: &Args) -> ExitCode {
	match args.stock_options().and_then(|stock| list_settings_text(&stock)) {
		Ok(text) => {
			print!("{text}");
			ExitCode::SUCCESS
		}
		Err(message) => {
			eprintln!("pz-client: {message}");
			ExitCode::FAILURE
		}
	}
}

/// `pzr script`: the single-player game plays the key script without a window and leaves.
fn play_script(
	client: &pz_client::args::ClientRun,
	path: &std::path::Path,
) -> ExitCode {
	let played = read_script(path).and_then(|script| run_script(client, &script));
	match played {
		Ok(updates) => {
			eprintln!("pz-client: the script ran {updates} updates");
			ExitCode::SUCCESS
		}
		Err(message) => {
			eprintln!("pz-client: {message}");
			ExitCode::FAILURE
		}
	}
}

/// `pzr script` with `--capture` or `--frames`: the script plays in the window, one update a frame, held at `--step-to`.
fn show_script(
	client: &pz_client::args::ClientRun,
	path: &std::path::Path,
) -> ExitCode {
	let result = read_script(path).and_then(|script| {
		let (x, y, level) = script.start;
		let start = move |_at| start_scripted(client, script, x, y, level);
		run(&client.window, start).and_then(|summary| write_report(&client.window, &summary))
	});
	match result {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("pz-client: {message}");
			ExitCode::FAILURE
		}
	}
}

/// The sound of the menu: the backend the settings (`audio.mode`, `-nosound`) and `PZR_AUDIO` choose, shared with the interface's Lua.
fn start_menu_audio(client: &pz_client::args::ClientRun) -> Result<InterfaceAudio, String> {
	let sound_options = SoundOptions::from_options(client.options.client.options());
	InterfaceAudio::start(
		client.window.settings_file.as_deref(),
		&client.window.settings,
		&client.window.install,
		&sound_options,
	)
}

/// The normal start: the window runs the stock's start (logo, terms, main menu) on the shipped interface Lua.
fn show_menu(client: &pz_client::args::ClientRun) -> ExitCode {
	let rules = match render_rules(&client.window) {
		Ok(rules) => rules,
		Err(message) => {
			eprintln!("pz-client: {message}");
			return ExitCode::from(2);
		}
	};
	let settings = match client_settings(&client.window) {
		Ok(settings) => settings,
		Err(message) => {
			eprintln!("pz-client: {message}");
			return ExitCode::from(2);
		}
	};
	let mut menu_options =
		MenuOptions::from_store(&client.options.client, client.cache_dir.clone())
			.with_fallback_glyph_font(rules.fallback_glyph_font)
			.with_close_failed_clips(
				settings.switches.value(CLOSE_FAILED_CLIPS).unwrap_or(false),
			)
			.with_skip_new_game_intro_wait(
				settings.switches.value(SKIP_NEW_GAME_INTRO_WAIT).unwrap_or(false),
			)
			.with_display_modes(pz_platform::primary_display_modes())
			.with_start_window(start_window_asked(&client.options.client, client.window.size))
			.with_random_seed(random_seed_from(&settings.numbers))
			.with_debug_mode(client.debug_mode)
			.with_command_line_settings(&client.window.settings)
			.with_driver_script(std::env::var_os(MENU_DRIVER_VARIABLE).map(PathBuf::from));
	// the stock writes the options file at once after it reads it, so every start leaves it in its format (spec/ui/options.md O4, O6)
	if let Err(why) = menu_options.store.write_at_start() {
		eprintln!("pz-client: {why}");
	}
	let result =
		LuaMenu::boot(&client.window.install, client.window.size, &menu_options).and_then(|menu| {
			let mut menu = menu.with_game(client.clone());
			menu.attach_audio(start_menu_audio(client)?);
			let summary = run_menu(&client.window, &mut menu)?;
			for error in distinct_errors(&menu.callback_errors()) {
				eprintln!("pz-client: lua callback error: {error}");
			}
			write_report(&client.window, &summary)
		});
	match result {
		Ok(()) => ExitCode::SUCCESS,
		Err(message) => {
			eprintln!("pz-client: {message}");
			ExitCode::FAILURE
		}
	}
}

/// The most distinct callback errors the client prints at its end.
const MOST_ERRORS_PRINTED: usize = 40;

/// The first line of each distinct callback error, in the order they first came, with how many times each came.
fn distinct_errors(errors: &[String]) -> Vec<String> {
	let mut counted: Vec<(String, usize)> = Vec::new();
	for error in errors {
		let line = error.lines().next().unwrap_or_default();
		match counted.iter_mut().find(|(seen, _)| seen == line) {
			Some((_, times)) => *times += 1,
			None => counted.push((line.to_owned(), 1)),
		}
	}
	counted.into_iter().take(MOST_ERRORS_PRINTED).map(|(line, times)| format!("{line} (x{times})")).collect()
}

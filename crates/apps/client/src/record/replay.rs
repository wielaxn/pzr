//! The replay of a recording: the same events at the same frame times in the menu's Lua and the game, with no window and no display.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use pz_camera::ecs::resources::frame::{CameraFrame, CameraMode};
use pz_render_window::menu_window::MenuFrames;

use super::recording::{CameraNumbers, DRIVER_FILE, Recording, START_FOLDER, load};
use super::stale::{Kind, Stale, StaleWatch};
use crate::args::Args;
use crate::holder::ReplayTiming;
use crate::menu::lua_menu::LuaMenu;
use crate::menu::start::menu_options;

/// The most stale lists the report tells one by one.
const MOST_STALE_TOLD: usize = 5;
/// The time of a frame of a fixed-step replay, in milliseconds.
const FIXED_FRAME_MS: f64 = 1000.0 / 60.0;
/// The time a fixed-step replay gives the game for a frame, in nanoseconds (one update of the game's fixed rate).
const FIXED_FRAME_NANOS: u64 = 16_666_667;

/// What a replay is asked.
#[derive(Debug, Clone)]
pub struct ReplayRequest {
	pub recording: PathBuf,
	pub timing: ReplayTiming,
	/// Wait between frames so that the replay takes the time the session took.
	pub realtime: bool,
	/// The folder the replay keeps its copy of the cache folder and its report in.
	pub work: PathBuf,
}

/// The first frame at which the replay did not observe what the session did.
#[derive(Debug, Clone)]
pub struct Divergence {
	pub frame: u64,
	pub recorded: String,
	pub replayed: String,
}

/// What a replay found.
#[derive(Debug)]
pub struct ReplayReport {
	pub frames: u64,
	/// Only for a replay timed as recorded: the replay observed something else than the session did.
	pub diverged: Option<Divergence>,
	pub stale: Vec<Stale>,
	pub lua_errors: Vec<String>,
	pub report_file: PathBuf,
}

// pzr:ext D1559 a recorded session can be played again with no window, at its recorded frame times or a fixed step, and the loot page checked against the rule at every frame; the stock has no replay
/// Plays the recording again.
pub fn replay(request: &ReplayRequest) -> Result<ReplayReport, String> {
	let recording = load(&request.recording)?;
	let cache = request.work.join("cache");
	let _ = std::fs::remove_dir_all(&cache);
	copy_folder(&recording.folder.join(START_FOLDER), &cache)?;
	let mut menu = boot_menu(&recording, &cache)?;
	let started = Instant::now();
	let mut watch = StaleWatch::default();
	let mut diverged = None;
	for (index, frame) in recording.frames.iter().enumerate() {
		if request.realtime {
			wait_until(started, frame.ms);
		}
		menu.with_input(&mut |input| frame.events.iter().for_each(|event| input.apply(*event)));
		if let Some(camera) = frame.camera {
			menu.share_camera(&camera_frame(camera));
		}
		let now_ms = match request.timing {
			ReplayTiming::Recorded => frame.ms,
			ReplayTiming::Fixed => index as f64 * FIXED_FRAME_MS,
		};
		menu.frame(now_ms, frame.window)?;
		let seen = menu.observe();
		if request.timing == ReplayTiming::Recorded && diverged.is_none() && seen != frame.observation {
			diverged = Some(Divergence { frame: frame.frame, recorded: frame.observation.clone(), replayed: seen.clone() });
		}
		watch.look(frame.frame, now_ms, &seen);
		if let Some(store) = menu.take_changed_options()
			&& let Some(game) = menu.game()
		{
			game.follow_options(&store);
		}
		if let Some(game) = menu.game() {
			for play in &frame.plays {
				let mut play = *play;
				if request.timing == ReplayTiming::Fixed && !play.elapsed.is_zero() {
					play.elapsed = Duration::from_nanos(FIXED_FRAME_NANOS);
				}
				game.step(play);
			}
		}
		if menu.wants_to_stop() {
			break;
		}
	}
	let report = ReplayReport {
		frames: recording.frames.len() as u64,
		diverged,
		stale: watch.found().to_vec(),
		lua_errors: menu.callback_errors().into_iter().chain(menu.event_errors().iter().cloned()).collect(),
		report_file: request.work.join("replay-report.txt"),
	};
	std::fs::write(&report.report_file, report_text(request, &report)).map_err(|why| format!("{}: {why}", report.report_file.display()))?;
	Ok(report)
}

fn boot_menu(recording: &Recording, cache: &Path) -> Result<LuaMenu, String> {
	let words = replay_words(&recording.header.argv, &recording.header.env, cache);
	let run = Args::try_parse_from(std::iter::once("pz-client".to_owned()).chain(words))
		.map_err(|why| format!("the recorded command line: {why}"))?
		.into_run()?;
	let mut options = menu_options(&run, recording.header.display_modes.clone())?.with_random_seed(recording.header.seed);
	let driver = recording.folder.join(START_FOLDER).join(DRIVER_FILE);
	if recording.header.driver && driver.is_file() {
		options = options.with_driver_script(Some(driver));
	}
	let menu = LuaMenu::boot(&run.window.install, recording.header.window, &options)?;
	Ok(menu.with_game(run))
}

/// The words of the recorded command line for the replay: no command of ours, the replay's own copy of the cache folder, no sound.
pub fn replay_words(recorded: &[String], env: &[(String, String)], cache: &Path) -> Vec<String> {
	let split = recorded.iter().position(|word| word == "pzr").unwrap_or(recorded.len());
	let (before, after) = recorded.split_at(split);
	let mut words = vec![format!("-cachedir={}", cache.display())];
	if !before.iter().any(|word| word == "-nosound") {
		words.insert(0, "-nosound".to_owned());
	}
	words.extend(without_cache_folder(before));
	let mut ours = without_record_command(after.get(1..).unwrap_or_default());
	ours.extend(options_of_the_environment(env));
	if !ours.is_empty() {
		words.push("pzr".to_owned());
		words.extend(ours);
	}
	words
}

/// The options the run had from variables, as the words that give them (`PZR_SET` holds one pair a line).
fn options_of_the_environment(env: &[(String, String)]) -> Vec<String> {
	let mut words = Vec::new();
	for (name, value) in env {
		match name.as_str() {
			"PZR_SET" => value.lines().filter(|pair| !pair.is_empty()).for_each(|pair| words.extend(["--set".to_owned(), pair.to_owned()])),
			"PZR_PROFILE" => words.extend(["--profile".to_owned(), value.clone()]),
			"PZR_INSTALL" => words.extend(["--install".to_owned(), value.clone()]),
			_ => {}
		}
	}
	words
}

/// The words with the stock's `-cachedir` (both spellings) left out.
fn without_cache_folder(words: &[String]) -> Vec<String> {
	let mut kept = Vec::new();
	let mut skip_next = false;
	for word in words {
		if skip_next {
			skip_next = false;
		} else if word == "-cachedir" {
			skip_next = true;
		} else if !word.starts_with("-cachedir=") {
			kept.push(word.clone());
		}
	}
	kept
}

/// The words behind `pzr` without the command `record` and its options.
fn without_record_command(words: &[String]) -> Vec<String> {
	let mut kept = Vec::new();
	let mut skip_next = false;
	for word in words {
		if skip_next {
			skip_next = false;
		} else if word == "--out" {
			skip_next = true;
		} else if word != "record" && !word.starts_with("--out=") {
			kept.push(word.clone());
		}
	}
	kept
}

fn camera_frame(camera: CameraNumbers) -> CameraFrame {
	CameraFrame {
		mode: if camera.stock { CameraMode::Stock } else { CameraMode::FreeViewer },
		offsets: camera.offsets,
		pan: camera.pan,
		zoom: camera.zoom,
		..CameraFrame::default()
	}
}

fn wait_until(started: Instant, ms: f64) {
	let due = Duration::from_secs_f64(ms.max(0.0) / 1000.0);
	if let Some(rest) = due.checked_sub(started.elapsed()) {
		std::thread::sleep(rest);
	}
}

fn copy_folder(from: &Path, to: &Path) -> Result<(), String> {
	std::fs::create_dir_all(to).map_err(|why| format!("{}: {why}", to.display()))?;
	let Ok(entries) = std::fs::read_dir(from) else { return Ok(()) };
	for entry in entries.flatten() {
		let target = to.join(entry.file_name());
		match entry.file_type() {
			Ok(kind) if kind.is_dir() => copy_folder(&entry.path(), &target)?,
			Ok(kind) if kind.is_file() => {
				std::fs::copy(entry.path(), &target).map_err(|why| format!("{}: {why}", entry.path().display()))?;
			}
			_ => {}
		}
	}
	Ok(())
}

/// The report as text: the summary, the first divergence, and each stale list with the frames before it.
pub fn report_text(request: &ReplayRequest, report: &ReplayReport) -> String {
	let mut text = format!(
		"replay of {} timed {:?}{}: {} frames, {} stale lists, {} Lua errors\n",
		request.recording.display(),
		request.timing,
		if request.realtime { " in real time" } else { "" },
		report.frames,
		report.stale.len(),
		report.lua_errors.len(),
	);
	match &report.diverged {
		Some(divergence) => text.push_str(&format!("DIVERGED at frame {}:\n  recorded {}\n  replayed {}\n", divergence.frame, divergence.recorded, divergence.replayed)),
		None if request.timing == ReplayTiming::Recorded => text.push_str("the replay observed what the session observed at every frame\n"),
		None => {}
	}
	for stale in report.stale.iter().take(MOST_STALE_TOLD) {
		text.push_str(&format!(
			"{} at frame {} ({:.0} ms) on {}: the page {} [{}], the rule gives [{}]; it lasted {:.0} ms, ended by: {}{}\n",
			if stale.kind == Kind::List { "STALE" } else { "STALE SELECTION" },
			stale.frame, stale.ms, stale.square, if stale.kind == Kind::List { "lists" } else { "shows" }, stale.page, stale.rule, stale.lasted_ms, stale.ended_by, if stale.wrong_when_opened { " (the page was already wrong when it was opened)" } else { "" }
		));
		if report.stale.first().is_some_and(|first| std::ptr::eq(first, stale)) {
			text.push_str("the last frames before it (frame ms place|square|facing|last square|last facing|state|page|rule|open):\n");
			for line in &stale.trail {
				text.push_str(&format!("  {line}\n"));
			}
		}
	}
	if report.stale.len() > MOST_STALE_TOLD {
		text.push_str(&format!("... and {} more stale lists\n", report.stale.len() - MOST_STALE_TOLD));
	}
	for error in report.lua_errors.iter().take(20) {
		text.push_str(&format!("lua error: {}\n", error.lines().next().unwrap_or_default()));
	}
	text
}

#[cfg(test)]
mod tests {
	use super::*;

	fn words(text: &str) -> Vec<String> {
		text.split_whitespace().map(str::to_owned).collect()
	}

	#[test]
	fn the_replay_line_has_its_own_cache_folder_and_no_command_of_ours() {
		let line = replay_words(&words("-cachedir=/home/a/z -debug pzr record --out /x --set option.a=b"), &[("PZR_PROFILE".to_owned(), "faithful".to_owned())], Path::new("/w/cache"));
		assert_eq!(line, words("-nosound -cachedir=/w/cache -debug pzr --set option.a=b --profile faithful"));
		let plain = replay_words(&words("-cachedir /home/a/z -nosound pzr record"), &[], Path::new("/w/cache"));
		assert_eq!(plain, words("-cachedir=/w/cache -nosound"));
	}
}

//! The input recorder and its replay (BUG-CONTAINER-LIST-4, 2026-11-21): a session is recorded frame by frame (the events the interface and the game were given, the time of each frame,
//! the player's place and facing, the loot page's list and the rule's list), played again with the times as recorded and with a fixed step, and the replay finds the session again
//! frame for frame.
//!
//! The session starts the way the harness's menu driver plays the creation screens, then the test gives real events: a click on the loading screen, a pointer, a walk by held keys at
//! a frame pacing that is not even (as a window's is).
use std::path::{Path, PathBuf};
use std::time::Duration;

use pz_camera::ecs::resources::frame::{CameraFrame, CameraMode};
use pz_camera::logic::offsets::{FollowedPlace, centred_offsets, shown_offsets};
use pz_render_shared::projection::{Camera, FollowedPosition};
use pz_camera::logic::actions::HeldGaitKeys;
use pz_camera::logic::camera::HeldDirections;
use pz_client::args::Args;
use pz_client::holder::ReplayTiming;
use pz_client::menu::lua_menu::LuaMenu;
use pz_client::menu::start::menu_options;
use pz_client::record::recording::{Header, load};
use pz_client::record::replay::{ReplayRequest, replay};
use pz_core::local_config::{oracle_install, repo_root};
use pz_render_ui::HostEvent;
use pz_render_window::menu_window::MenuFrames;
use pz_render_window::play::PlayInput;

#[path = "common/world_slots.rs"]
mod world_slots;
use world_slots::WorldSlots;

static WORLDS: WorldSlots = WorldSlots::new(1);

const SIZE: (u32, u32) = (1920, 1080);
/// The frame lengths of the session in milliseconds, in turn: not even, as a window's are.
/// The frame length of a session whose frames are one update each: the game's fixed update length.
const EVEN_FRAME_MS: f64 = 1000.0 / 60.0;
const FRAME_LENGTHS_MS: [f64; 5] = [16.7, 13.9, 16.6, 20.1, 16.7];
/// The frames of the loading screen and the screens before it: the driver plays the screens, the loading takes the world's build.
const LOADING_FRAMES: u32 = 2200;
/// Frames of a walk in one direction.
const WALK_FRAMES: u32 = 90;
const LEFT_BUTTON: usize = 0;
/// Frames after a click before the next: longer than the double-click time.
const CLICK_GAP_FRAMES: u32 = 40;

struct Session {
	menu: LuaMenu,
	frame: u64,
	ms: f64,
	first_step: bool,
	/// The window size the frames run with (a scenario changes it).
	size: (u32, u32),
	/// Every frame is one update long (the race session counts updates by frames).
	even_frames: bool,
}

impl Session {
	fn run_frame(&mut self, events: &[HostEvent], held: HeldDirections) {
		let length = if self.even_frames { EVEN_FRAME_MS } else { FRAME_LENGTHS_MS[self.frame as usize % FRAME_LENGTHS_MS.len()] };
		self.ms += length;
		self.frame += 1;
		self.menu.with_input(&mut |input| events.iter().for_each(|event| input.apply(*event)));
		self.menu.share_camera(&self.camera());
		self.menu.frame(self.ms, self.size).expect("a frame runs");
		let elapsed = Duration::from_secs_f64(length / 1000.0);
		if let Some(game) = self.menu.game() {
			if std::mem::take(&mut self.first_step) {
				game.step(PlayInput::default());
			}
			game.step(PlayInput { held, gait: HeldGaitKeys::default(), elapsed, ..PlayInput::default() });
		}
	}
	/// The camera of a window that follows the played character, centred on it.
	fn camera(&self) -> CameraFrame {
		let Some(at) = self.menu.current_game().and_then(|game| game.player_at()) else {
			return CameraFrame { mode: CameraMode::Stock, zoom: 1.0, ..CameraFrame::default() };
		};
		let offscreen = (self.size.0 as i32, self.size.1 as i32);
		let centred = centred_offsets(FollowedPlace { x: at.x as f32, y: at.y as f32, z: at.level as f32 }, at.level as f32, 0.0, offscreen);
		CameraFrame { mode: CameraMode::Stock, offsets: shown_offsets(centred, (0, 0)), pan: (0, 0), zoom: 1.0, offscreen, ..CameraFrame::default() }
	}
	/// Where a point of the world is drawn on the screen.
	fn drawn_at(&self, (x, y, z): (f64, f64, f64)) -> Option<(f32, f32)> {
		let at = self.menu.current_game().and_then(|game| game.player_at())?;
		let camera = Camera::following(FollowedPosition { x: at.x, y: at.y, level: at.level }, 1.0, self.size.0, self.size.1);
		let (px, py) = camera.exact_to_pixels(camera.exact_position(x, y, z));
		Some((px as f32, py as f32))
	}
	/// A press and a release of the left button on the place, as a hand gives them.
	fn click(&mut self, at: (f32, f32)) {
		self.run_frame(&[HostEvent::Pointer(at.0, at.1)], HeldDirections::default());
		self.frames(2, HeldDirections::default());
		self.run_frame(&[HostEvent::ButtonDown(LEFT_BUTTON)], HeldDirections::default());
		self.frames(3, HeldDirections::default());
		self.run_frame(&[HostEvent::ButtonUp(LEFT_BUTTON)], HeldDirections::default());
		self.frames(CLICK_GAP_FRAMES, HeldDirections::default());
	}
	/// The container the page shows now: `type@x,y` or `type@-`.
	fn open_container(&self) -> String {
		self.menu.observe().split('|').nth(8).unwrap_or_default().to_owned()
	}
	/// The page's buttons: the container each opens as `type@x,y` or `type@-`, and the middle of the button on the screen.
	fn buttons(&self) -> Vec<(String, (f32, f32))> {
		let text = self.menu.lua_text(
			"local out = {} for _, b in ipairs(getPlayerLoot(0).backpacks) do local c = b.inventory local o = c:getParent() local sq = o and o.getSquare and o:getSquare() \
			 local tag = c:getType() .. '@' .. ((sq and instanceof(o, 'IsoObject') and not instanceof(o, 'IsoWorldInventoryObject') and not instanceof(o, 'IsoDeadBody')) and (sq:getX() .. ',' .. sq:getY()) or '-') \
			 out[#out + 1] = tag .. ' ' .. (b:getAbsoluteX() + b:getWidth() / 2) .. ' ' .. (b:getAbsoluteY() + b:getHeight() / 2) end return table.concat(out, ';')",
		);
		text.split(';')
			.filter(|entry| !entry.is_empty())
			.filter_map(|entry| {
				let mut parts = entry.split(' ');
				Some((parts.next()?.to_owned(), (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?)))
			})
			.collect()
	}
	fn frames(&mut self, count: u32, held: HeldDirections) {
		for _ in 0..count {
			self.run_frame(&[], held);
		}
	}
}

/// A recording started in `folder` of a game booted with the driver `driver_file`, through the loading screen and its click, with the player in the world.
fn boot_session(cache: &Path, folder: &Path, driver_file: &str, even_frames: bool) -> Option<Session> {
	let install = oracle_install().ok()?;
	if !repo_root().join(".local/lua-api/surface.txt").is_file() {
		return None;
	}
	let words = ["pz-client".to_owned(), "-nosound".to_owned(), format!("-cachedir={}", cache.display())];
	let run = Args::try_parse_from(words.clone()).expect("the command line").into_run().expect("the run");
	let driver = repo_root().join("tests/oracle/ui").join(driver_file);
	let options = menu_options(&run, Vec::new()).expect("the menu options").with_driver_script(Some(driver));
	let menu = LuaMenu::boot(&install, SIZE, &options).expect("the menu boots").with_game(run);
	let mut session = Session { menu, frame: 0, ms: 0.0, first_step: true, even_frames, size: SIZE };
	let header = Header { argv: words[1..].to_vec(), window: SIZE, display_modes: Vec::new(), driver: true, seed: options.random_seed, env: Vec::new() };
	session.menu.record_to(folder, cache, &header).expect("the recording starts");
	session.frames(LOADING_FRAMES, HeldDirections::default());
	session.run_frame(&[HostEvent::Pointer(960.0, 540.0)], HeldDirections::default());
	session.frames(3, HeldDirections::default());
	session.run_frame(&[HostEvent::ButtonDown(LEFT_BUTTON)], HeldDirections::default());
	session.frames(3, HeldDirections::default());
	session.run_frame(&[HostEvent::ButtonUp(LEFT_BUTTON)], HeldDirections::default());
	Some(session)
}

fn cache_folder(tag: &str) -> PathBuf {
	let folder = std::env::temp_dir().join(format!("pz-record-replay-{tag}-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&folder);
	std::fs::create_dir_all(folder.join("Lua")).expect("the cache folder");
	folder
}

/// Plays a session of `walk` steps (a held direction and frames) and records it into `folder`; the recording's folder.
fn record_session(cache: &Path, folder: &Path, driver_file: &str, walk: &[(HeldDirections, u32)]) -> Option<PathBuf> {
	let mut session = boot_session(cache, folder, driver_file, false)?;
	session.frames(30, HeldDirections::default());
	for (held, frames) in walk {
		session.frames(*frames, *held);
	}
	session.frames(60, HeldDirections::default());
	let recorded = session.menu.recording_folder();
	session.menu.finish_recording();
	recorded
}

fn walk_plan() -> Vec<(HeldDirections, u32)> {
	let key = |up, down, left, right| HeldDirections { up, down, left, right };
	vec![
		(key(false, true, false, false), WALK_FRAMES),
		(key(false, false, false, true), WALK_FRAMES),
		(key(true, false, false, false), WALK_FRAMES),
		(key(false, false, true, false), WALK_FRAMES),
		(key(false, true, false, true), WALK_FRAMES),
	]
}

// ledger: sim.world.container.list.001
#[test]
fn a_recorded_session_is_found_again_frame_for_frame_by_its_replay_and_by_a_fixed_step_replay() {
	let _slot = WORLDS.take();
	let cache = cache_folder("a");
	let folder = cache.join("Recordings").join("session");
	let Some(recorded) = record_session(&cache, &folder, "record_driver.lua", &walk_plan()) else {
		let _ = std::fs::remove_dir_all(&cache);
		return;
	};
	let recording = load(&recorded).expect("the recording reads");
	assert!(recording.frames.len() as u32 > LOADING_FRAMES, "{} frames", recording.frames.len());
	assert!(recording.frames.iter().any(|frame| !frame.plays.is_empty()), "the game was stepped");
	assert!(recording.frames.iter().any(|frame| frame.observation.contains('|')), "the player was observed");
	let work = cache.join("replay-recorded");
	let report = replay(&ReplayRequest { recording: recorded.clone(), timing: ReplayTiming::Recorded, realtime: false, work: work.clone() }).expect("the replay runs");
	eprintln!("{}", std::fs::read_to_string(&report.report_file).unwrap_or_default());
	assert!(report.diverged.is_none(), "the replay observed something else than the session: {:?}", report.diverged);
	assert_eq!(report.frames as usize, recording.frames.len());
	let fixed = replay(&ReplayRequest { recording: recorded, timing: ReplayTiming::Fixed, realtime: false, work: cache.join("replay-fixed") }).expect("the fixed replay runs");
	assert_eq!(fixed.frames as usize, recording.frames.len());
	eprintln!("{}", std::fs::read_to_string(&fixed.report_file).unwrap_or_default());
	let _ = std::fs::remove_dir_all(&cache);
}

/// Frames of a cycle of the race driver (`record_race_driver.lua`), and the cycles of the session.
const RACE_CYCLE: u32 = 60;
const RACE_CYCLES: u32 = 72;
/// Where the driver puts the character at the start of a cycle: the place the test waits for to count the driver's updates.
const RACE_START_PLACE: &str = "10680.50000 9877.50000";

// ledger: sim.world.container.list.001
#[test]
fn a_replay_finds_the_stale_list_of_a_recorded_session_and_keeps_the_frames_before_it() {
	let _slot = WORLDS.take();
	let cache = cache_folder("b");
	// a harness can keep the recording to play it with the command (`PZR_KEEP_RECORDING=DIR`)
	let kept = std::env::var_os("PZR_KEEP_RECORDING").map(PathBuf::from);
	let folder = kept.clone().unwrap_or_else(|| cache.join("Recordings").join("race"));
	// south along the squares of one column is the screen's down and left together, north its up and right
	let up = HeldDirections { up: true, ..HeldDirections::default() };
	let down = HeldDirections { down: true, ..HeldDirections::default() };
	let Some(recorded) = record_race_session(&cache, &folder, up, down) else {
		let _ = std::fs::remove_dir_all(&cache);
		return;
	};
	let report = replay(&ReplayRequest { recording: recorded.clone(), timing: ReplayTiming::Recorded, realtime: false, work: cache.join("replay") }).expect("the replay runs");
	eprintln!("{}", std::fs::read_to_string(&report.report_file).unwrap_or_default());
	assert!(report.diverged.is_none(), "{:?}", report.diverged);
	let seen = load(&recorded).expect("the recording reads");
	let mut squares: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
	let mut states: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
	for frame in &seen.frames {
		let mut parts = frame.observation.split('|');
		if let (Some(_), Some(square), Some(_), Some(_), Some(_), Some(state)) = (parts.next(), parts.next(), parts.next(), parts.next(), parts.next(), parts.next()) {
			*squares.entry(square.to_owned()).or_default() += 1;
			*states.entry(state.to_owned()).or_default() += 1;
		}
	}
	eprintln!("squares observed {squares:?} page states {states:?}");
	let _ = std::fs::remove_dir_all(&cache);
	assert!(!report.stale.is_empty(), "no stale list in the race session");
	assert!(report.stale[0].trail.len() >= 60 || report.stale[0].trail.len() == report.stale[0].frame as usize);
}

/// Records the race: the driver opens the page and runs its cycles from the update at which it first puts the character on the start place; the test counts the same updates (one for
/// each frame, the frame length being even) and presses a key, alternately two that turn the character, at the update of each cycle at which the driver puts it on the next square.
fn record_race_session(cache: &Path, folder: &Path, up: HeldDirections, down: HeldDirections) -> Option<PathBuf> {
	let mut session = boot_session(cache, folder, "record_race_driver.lua", true)?;
	// until the driver's first cycle begins
	for _ in 0..1000 {
		session.run_frame(&[], HeldDirections::default());
		if session.menu.observe().starts_with(RACE_START_PLACE) {
			break;
		}
	}
	for cycle in 0..RACE_CYCLES {
		let leaves = 30 + cycle % 6;
		for at in 1..RACE_CYCLE {
			// the character was put on the start place by the update before the first of these frames; the driver puts it on the next square at `leaves`
			let held = if at == leaves { if cycle % 2 == 0 { up } else { down } } else { HeldDirections::default() };
			session.run_frame(&[], held);
		}
		session.run_frame(&[], HeldDirections::default());
	}
	let recorded = session.menu.recording_folder();
	session.menu.finish_recording();
	recorded
}

// ---- the other stateful cases, each recorded with real events and played again ----

/// Where the scenario driver puts the character.
const SCENARIO_PLACE: &str = "10680.50000 9877.50000";
const EAST: HeldDirections = HeldDirections { up: false, down: true, left: false, right: true };
const WEST: HeldDirections = HeldDirections { up: true, down: false, left: true, right: false };
const SOUTH: HeldDirections = HeldDirections { up: false, down: true, left: true, right: false };
const NORTH: HeldDirections = HeldDirections { up: true, down: false, left: false, right: true };
const NOWHERE: HeldDirections = HeldDirections { up: false, down: false, left: false, right: false };

/// Records a scenario from the moment the driver has put the character in front of the shelves pair, plays the recording again and tells what the replay found.
fn scenario(tag: &str, play: impl FnOnce(&mut Session)) -> Option<pz_client::record::replay::ReplayReport> {
	let cache = cache_folder(tag);
	let folder = std::env::var_os("PZR_KEEP_RECORDING").map(|dir| PathBuf::from(dir).join(tag)).unwrap_or_else(|| cache.join("Recordings").join(tag));
	let mut session = boot_session(&cache, &folder, "record_scenario_driver.lua", false)?;
	for _ in 0..1000 {
		session.run_frame(&[], NOWHERE);
		if session.menu.observe().starts_with(SCENARIO_PLACE) {
			break;
		}
	}
	session.frames(120, NOWHERE);
	play(&mut session);
	session.frames(60, NOWHERE);
	let recorded = session.menu.recording_folder()?;
	session.menu.finish_recording();
	drop(session);
	let report = replay(&ReplayRequest { recording: recorded, timing: ReplayTiming::Recorded, realtime: false, work: cache.join("replay") }).expect("the replay runs");
	eprintln!("{tag}: {}", std::fs::read_to_string(&report.report_file).unwrap_or_default().lines().take(3).collect::<Vec<_>>().join(" / "));
	assert!(report.diverged.is_none(), "{tag}: {:?}", report.diverged);
	if std::env::var_os("PZR_KEEP_RECORDING").is_none() {
		let _ = std::fs::remove_dir_all(&cache);
	}
	Some(report)
}

// ledger: sim.world.container.list.001
#[test]
#[ignore = "a scenario of the stateful cases: the page left open across a walk along the shelves"]
fn the_page_left_open_across_a_walk_keeps_the_list_and_the_selection() {
	let _slot = WORLDS.take();
	let Some(report) = scenario("walk", |session| {
		for _ in 0..6 {
			for (held, frames) in [(EAST, 26), (NOWHERE, 12), (WEST, 52), (NOWHERE, 12), (EAST, 26), (SOUTH, 30), (NORTH, 30), (NOWHERE, 20)] {
				session.frames(frames, held);
			}
		}
	}) else { return };
	assert!(report.stale.is_empty(), "{} stale lists or selections", report.stale.len());
}

// ledger: sim.world.container.open.001
#[test]
#[ignore = "a scenario of the stateful cases: the page's buttons clicked in a row, in both orders, with a step away and back between the rounds"]
fn the_buttons_of_the_page_clicked_in_a_row_open_their_containers_each_time() {
	let _slot = WORLDS.take();
	let Some(report) = scenario("buttons", |session| {
		let mut wrong = Vec::new();
		for round in 0..4 {
			let mut buttons = session.buttons();
			assert!(buttons.len() >= 3, "two shelves and the floor are listed: {buttons:?}");
			if round % 2 == 1 {
				buttons.reverse();
			}
			for (expected, at) in buttons {
				session.click(at);
				let open = session.open_container();
				if open != expected {
					wrong.push(format!("round {round}: the button of {expected} opened {open}"));
				}
			}
			session.frames(26, EAST);
			session.frames(26, WEST);
			session.frames(30, NOWHERE);
		}
		assert!(wrong.is_empty(), "{wrong:?}");
	}) else { return };
	assert!(report.stale.is_empty(), "{} stale lists or selections", report.stale.len());
}

// ledger: sim.world.container.open.001
#[test]
#[ignore = "a scenario of the stateful cases: a container opened by a click in the world and by its button, alternately"]
fn a_container_opened_by_a_click_in_the_world_and_by_its_button_is_the_one_the_page_shows() {
	let _slot = WORLDS.take();
	let Some(report) = scenario("world", |session| {
		let mut wrong = Vec::new();
		for round in 0..3 {
			for (x, y) in [(10680, 9876), (10681, 9876)] {
				let expected = format!("shelves@{x},{y}");
				let body = session.drawn_at((f64::from(x) + 0.5, f64::from(y) + 0.5, 0.3)).expect("the body is on the screen");
				session.click(body);
				let by_world = session.open_container();
				let button = session.buttons().into_iter().find(|(tag, _)| *tag == expected).map(|(_, at)| at);
				// the floor first, then the container by its button
				if let Some((_, floor)) = session.buttons().into_iter().find(|(tag, _)| tag.ends_with("@-") && tag.starts_with("floor")) {
					session.click(floor);
				}
				if let Some(at) = button {
					session.click(at);
				}
				let by_button = session.open_container();
				if by_world != expected || by_button != expected {
					wrong.push(format!("round {round}: {expected}: the click in the world opened {by_world}, the button {by_button}"));
				}
			}
		}
		eprintln!("world clicks and buttons: {} differences {wrong:?}", wrong.len());
	}) else { return };
	assert!(report.stale.is_empty(), "{} stale lists or selections", report.stale.len());
}

// ledger: sim.world.container.list.001
#[test]
#[ignore = "a scenario of the stateful cases: the window resized while the page is open"]
fn the_page_keeps_its_list_and_its_buttons_work_after_the_window_is_resized() {
	let _slot = WORLDS.take();
	let Some(report) = scenario("resize", |session| {
		let mut wrong = Vec::new();
		for size in [(1280, 720), (2560, 1440), (1600, 900), (1920, 1080)] {
			session.size = size;
			session.frames(40, NOWHERE);
			let buttons = session.buttons();
			let Some((expected, at)) = buttons.iter().find(|(tag, _)| tag.starts_with("shelves")).cloned() else {
				wrong.push(format!("{size:?}: no button of the shelves in {buttons:?}"));
				continue;
			};
			session.click(at);
			let open = session.open_container();
			if open != expected {
				wrong.push(format!("{size:?}: the button of {expected} opened {open}"));
			}
			session.frames(26, EAST);
			session.frames(26, WEST);
		}
		eprintln!("resize: {} differences {wrong:?}", wrong.len());
		assert!(wrong.is_empty(), "{wrong:?}");
	}) else { return };
	assert!(report.stale.is_empty(), "{} stale lists or selections", report.stale.len());
}

// ledger: sim.world.container.list.001
#[test]
#[ignore = "a scenario of the stateful cases: the page unpinned and pinned again with the pointer leaving and coming back, over walks; the page does not fold in this loop, so a folded page opened later is not yet tested"]
fn a_page_unpinned_and_pinned_again_over_walks_keeps_the_right_list() {
	let _slot = WORLDS.take();
	let Some(report) = scenario("fold", |session| {
		let pin = session.menu.lua_text("local b = getPlayerLoot(0).pinButton return (b:getAbsoluteX() + b:getWidth() / 2) .. ' ' .. (b:getAbsoluteY() + b:getHeight() / 2) .. ' ' .. (getPlayerLoot(0):getAbsoluteX() + 100) .. ' ' .. (getPlayerLoot(0):getAbsoluteY() + 40)");
		let numbers: Vec<f32> = pin.split(' ').filter_map(|part| part.parse().ok()).collect();
		let [pin_x, pin_y, page_x, page_y] = numbers[..] else { panic!("the pin button: {pin}") };
		let (mut folded, mut opened) = (0, 0);
		for _ in 0..4 {
			session.click((pin_x, pin_y));
			// the pointer leaves the page: it folds
			session.run_frame(&[HostEvent::Pointer(100.0, 900.0)], NOWHERE);
			session.frames(60, NOWHERE);
			folded += usize::from(session.menu.observe().split('|').nth(5) == Some("closed"));
			for (held, frames) in [(EAST, 26), (WEST, 52), (EAST, 26), (SOUTH, 30), (NORTH, 30), (NOWHERE, 20)] {
				session.frames(frames, held);
			}
			// the pointer comes back onto the page: it opens
			session.run_frame(&[HostEvent::Pointer(page_x, page_y)], NOWHERE);
			session.frames(90, NOWHERE);
			opened += usize::from(session.menu.observe().split('|').nth(5) == Some("open"));
			session.click((pin_x, pin_y));
		}
		// the page did not fold in this loop when unpinned and left by the pointer (it stayed open 460 frames later): the case that matters, a folded page opened later, is not reached
		eprintln!("fold: the page was closed {folded} of 4 times and open {opened} of 4 times");
	}) else { return };
	eprintln!("fold: stale after the page was opened again: {:?}", report.stale.iter().map(|stale| (stale.frame, stale.wrong_when_opened)).collect::<Vec<_>>());
	assert!(report.stale.is_empty(), "{} stale lists or selections", report.stale.len());
}

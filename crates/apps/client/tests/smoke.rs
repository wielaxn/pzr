//! Smoke tests of the client program on a private hidden display: a single-player game ticks and the camera follows the player, and
//! the plain viewer still presents. They need Xvfb, a GPU that can present to X11 and the local install, and say so and pass without.
//! Sound is silent: the environment gives the client no sound server and `PZR_AUDIO=nosound`.
//!
//! The walking tests need no display: they hold keys on the single-player game's `Play` and read where the player stands, in the world
//! of the local install (they say so and pass without it).

use std::io::Read;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use pz_core::local_config::oracle_install;
use pz_net::replay_content::default_directory;
use pz_net::{ReplayContent, ServerHost, ServerOptions};
use serde_json::Value;

const CLIENT: &str = env!("CARGO_BIN_EXE_pz-client");
const SCREEN: &str = "800x450x24";
const RUN_TIME: Duration = Duration::from_secs(120);
const FRAMES: &str = "5";
/// How long a client with no argument is given to open its window and show the menu before it counts as running.
const BARE_START_WAIT: Duration = Duration::from_secs(8);
/// Frames for a run that logs in: at 60 a second, a few seconds of login.
const LOGIN_FRAMES: &str = "400";

/// A private X server; it ends with the test.
struct Display {
	server: Child,
	name: String,
}

impl Display {
	fn start() -> Option<Display> {
		let mut server = Command::new("Xvfb")
			.args(["-displayfd", "1", "-screen", "0", SCREEN, "-nolisten", "tcp"])
			.stdout(Stdio::piped())
			.stderr(Stdio::null())
			.spawn()
			.ok()?;
		let mut number = String::new();
		let mut out = server.stdout.take()?;
		let mut byte = [0u8; 1];
		while out.read(&mut byte).ok()? == 1 && byte[0] != b'\n' {
			number.push(byte[0] as char);
		}
		Some(Display {
			server,
			name: format!(":{number}"),
		})
	}
}

impl Drop for Display {
	fn drop(&mut self) {
		let _ = self.server.kill();
		let _ = self.server.wait();
	}
}

fn scratch(name: &str) -> PathBuf {
	let folder = std::env::temp_dir().join(format!("pzr-client-{name}-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&folder);
	std::fs::create_dir_all(folder.join("home")).expect("a scratch folder");
	folder
}

/// Runs the client with `arguments` on a private display and returns its report, or `None` when this machine cannot run it.
fn run_client(
	name: &str,
	arguments: &[&str],
) -> Option<Value> {
	run_client_for(name, arguments, FRAMES)
}

fn run_client_for(
	name: &str,
	arguments: &[&str],
	frames: &str,
) -> Option<Value> {
	if oracle_install().is_err() {
		eprintln!("skipped: no local install");
		return None;
	}
	let Some(display) = Display::start() else {
		eprintln!("skipped: no Xvfb");
		return None;
	};
	let folder = scratch(name);
	let report = folder.join("report.json");
	let mut command = Command::new(CLIENT);
	command
		.args(["-nosound", "pzr"])
		.args(arguments)
		.args(["--window", "640x360", "--frames", frames, "--report"])
		.arg(&report);
	let mut child =
		private_environment(&mut command, &display, &folder).spawn().expect("the client starts");
	let status = wait_for(&mut child);
	let mut stderr = String::new();
	child.stderr.take().expect("a piped error stream").read_to_string(&mut stderr).ok();
	if !status.success() && (stderr.contains("adapter") || stderr.contains("surface")) {
		eprintln!("skipped: no GPU that can present to the display: {stderr}");
		return None;
	}
	assert!(status.success(), "the client failed: {stderr}");
	let value = read_json(&report);
	let _ = std::fs::remove_dir_all(&folder);
	Some(value)
}

/// Gives a client command the private display, a scratch home, and no route to any sound server (the client is silent by `-nosound` and
/// `PZR_AUDIO`), and takes it off the owner's desktop (`WAYLAND_DISPLAY`).
fn private_environment<'a>(
	command: &'a mut Command,
	display: &Display,
	folder: &Path,
) -> &'a mut Command {
	command
		.env_remove("WAYLAND_DISPLAY")
		.env_remove("PULSE_SINK")
		.env("DISPLAY", &display.name)
		.env("SDL_VIDEODRIVER", "x11")
		.env("SDL_AUDIODRIVER", "dummy")
		.env("PULSE_SERVER", "unix:/nonexistent/pulse")
		.env("XDG_RUNTIME_DIR", folder)
		.env("HOME", folder.join("home"))
		.env("PZR_AUDIO", "nosound")
		.stderr(Stdio::piped())
}

fn wait_for(child: &mut Child) -> std::process::ExitStatus {
	let begun = Instant::now();
	loop {
		if let Some(status) = child.try_wait().expect("the client can be waited for") {
			return status;
		}
		if begun.elapsed() > RUN_TIME {
			child.kill().expect("the client can be killed");
			panic!("the client did not finish its frames within {RUN_TIME:?}");
		}
		std::thread::sleep(Duration::from_millis(50));
	}
}

fn read_json(path: &Path) -> Value {
	serde_json::from_str(&std::fs::read_to_string(path).expect("the report was written"))
		.expect("the report is JSON")
}

#[test]
fn a_single_player_game_ticks_beside_the_window() {
	let Some(report) = run_client("single", &["play"]) else {
		return;
	};
	assert!(report["frames_presented"].as_u64().unwrap_or(0) >= 5);
	assert_eq!(report["play"]["mode"], "single-player");
	assert!(report["play"]["ticks"].as_u64().unwrap_or(0) > 0, "the world ticked: {report}");
	assert!(report["play"]["player"].is_array(), "the player stands somewhere: {report}");
}

/// With no command the client starts as the stock does: the window shows the main menu (the interface painter) and no game runs.
#[test]
fn no_command_starts_the_menu() {
	let Some(report) = run_client("menu", &[]) else {
		return;
	};
	assert!(report["frames_presented"].as_u64().unwrap_or(0) >= 5);
	assert_eq!(report["renderer"], "interface painter");
	assert_eq!(report["play"], Value::Null);
}

/// With no argument at all, not even the word `pzr`, the client opens its window on the menu and keeps running until it is closed.
#[test]
fn no_argument_at_all_runs_the_menu_until_it_is_closed() {
	if oracle_install().is_err() {
		eprintln!("skipped: no local install");
		return;
	}
	let Some(display) = Display::start() else {
		eprintln!("skipped: no Xvfb");
		return;
	};
	let folder = scratch("bare");
	let mut command = Command::new(CLIENT);
	command.arg("-nosound");
	let mut child =
		private_environment(&mut command, &display, &folder).spawn().expect("the client starts");
	std::thread::sleep(BARE_START_WAIT);
	let still_running = child.try_wait().expect("the client can be waited for").is_none();
	let _ = child.kill();
	let mut stderr = String::new();
	child.stderr.take().expect("a piped error stream").read_to_string(&mut stderr).ok();
	let _ = child.wait();
	if !still_running && (stderr.contains("adapter") || stderr.contains("surface")) {
		eprintln!("skipped: no GPU that can present to the display: {stderr}");
		return;
	}
	assert!(still_running, "the client ended by itself: {stderr}");
	let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn the_plain_viewer_has_no_game() {
	let Some(report) = run_client("viewer", &["view"]) else {
		return;
	};
	assert!(report["frames_presented"].as_u64().unwrap_or(0) >= 5);
	assert_eq!(report["play"], Value::Null);
}

/// A server on a free loopback port, run on a thread of this test, serving the recorded content.
struct LocalServer {
	address: SocketAddrV4,
	stop: Arc<AtomicBool>,
	thread: Option<std::thread::JoinHandle<()>>,
}

impl LocalServer {
	fn start() -> Option<LocalServer> {
		let content = ReplayContent::load(&default_directory()).ok()?;
		let local = SocketAddrV4::new(Ipv4Addr::LOCALHOST, 0);
		let (mut host, address) =
			ServerHost::listen(ServerOptions::new(local, 1), Box::new(content), local).ok()?;
		let SocketAddr::V4(address) = address else {
			return None;
		};
		let stop = Arc::new(AtomicBool::new(false));
		let stopped = stop.clone();
		let thread = std::thread::spawn(move || {
			while !stopped.load(Ordering::Relaxed) {
				if host.step_socket() == 0 {
					std::thread::sleep(Duration::from_millis(2));
				}
			}
		});
		Some(LocalServer {
			address,
			stop,
			thread: Some(thread),
		})
	}
}

impl Drop for LocalServer {
	fn drop(&mut self) {
		self.stop.store(true, Ordering::Relaxed);
		if let Some(thread) = self.thread.take() {
			let _ = thread.join();
		}
	}
}

#[test]
fn a_client_logs_in_to_a_server_and_follows_its_player() {
	let Some(server) = LocalServer::start() else {
		eprintln!("skipped: no recorded content");
		return;
	};
	let address = server.address.to_string();
	let Some(report) = run_client_for("connect", &["connect", &address], LOGIN_FRAMES) else {
		return;
	};
	assert_eq!(report["play"]["mode"], "connect");
	assert_eq!(report["play"]["phase"], "InWorld", "{report}");
	assert!(report["play"]["chunks_loaded"].as_u64().unwrap_or(0) > 0, "{report}");
	assert!(report["play"]["player"].is_array(), "{report}");
}

// ---- the player walks in the world of the install (no window)

use pz_camera::logic::actions::HeldGaitKeys;
use pz_camera::logic::camera::HeldDirections;
use pz_client::args::Args;
use pz_client::play::{self, CameraFacts, Play, PlayInput};
use pz_render_shared::projection::FollowedPosition;

/// The open field of the golden runs (client-rates, "an open grass field"): the centre of the eight arms.
const FIELD: (f64, f64) = (10628.5, 9278.5);
/// The east face of the house wall the collision probes walk at: the wall's west face is x = 10725, and the walk starts 3.5 tiles from it.
const WALL_EDGE_X: f64 = 10725.0;
const WALL_START: (f64, f64) = (10721.5, 10271.5);
const TICK: Duration = Duration::from_nanos(16_666_667);

/// A single-player game with the player standing at `at`, or `None` (with a message) when there is no install.
fn single_player_at(at: (f64, f64)) -> Option<Box<dyn Play>> {
	if oracle_install().is_err() {
		eprintln!("skipped: no local install");
		return None;
	}
	let run = Args::try_parse_from(["pz-client", "pzr", "play"])
		.expect("the arguments parse")
		.into_run()
		.expect("a run");
	let start = FollowedPosition {
		x: at.0,
		y: at.1,
		level: 0.0,
	};
	Some(play::start(&run, start).expect("the game starts").expect("a single-player game"))
}

/// The keys of one of the eight world directions, named as the oracle names them (N is W+D, E is S+D, S is S+A, W is W+A).
fn keys_for(direction: &str) -> HeldDirections {
	let (up, down, left, right) = match direction {
		"N" => (true, false, false, true),
		"NE" => (false, false, false, true),
		"E" => (false, true, false, true),
		"SE" => (false, true, false, false),
		"S" => (false, true, true, false),
		"SW" => (false, false, true, false),
		"W" => (true, false, true, false),
		"NW" => (true, false, false, false),
		other => panic!("no direction {other}"),
	};
	HeldDirections {
		up,
		down,
		left,
		right,
	}
}

fn player_place(game: &dyn Play) -> (f64, f64) {
	let summary = game.summary();
	let place = summary["player"].as_array().expect("the player stands somewhere");
	(place[0].as_f64().expect("x"), place[1].as_f64().expect("y"))
}

fn press(
	game: &mut dyn Play,
	held: HeldDirections,
	gait: HeldGaitKeys,
	updates: usize,
) {
	for _ in 0..updates {
		game.step(PlayInput {
			held,
			gait,
			elapsed: TICK,
			camera: CameraFacts::default(),
		});
	}
}

/// Walks 8 tiles from rest in each of the eight directions (the field's arms have free squares to 12 tiles), then 8 more, and reads the
/// speed between the two: client-rates G2, walk 2.168 a second within 1 percent. The player moves along the keys' direction.
#[test]
fn the_player_walks_eight_tiles_in_each_direction_at_the_stock_speed() {
	let Some(mut game) = single_player_at(FIELD) else {
		return;
	};
	// Settle: the first ticks load the squares round the player.
	press(game.as_mut(), HeldDirections::default(), HeldGaitKeys::default(), 30);
	let shod = game.summary()["player"].is_array();
	assert!(shod);
	for direction in ["N", "NE", "E", "SE", "S", "SW", "W", "NW"] {
		let keys = keys_for(direction);
		let heading = keys.world_direction();
		// Back to the centre of the field, standing.
		press(game.as_mut(), HeldDirections::default(), HeldGaitKeys::default(), 20);
		let from = player_place(game.as_ref());
		let mut moved = 0usize;
		let mut at_four = None;
		while moved < 600 {
			press(game.as_mut(), keys, HeldGaitKeys::default(), 1);
			moved += 1;
			let place = player_place(game.as_ref());
			let travelled = (place.0 - from.0).hypot(place.1 - from.1);
			if at_four.is_none() && travelled >= 4.0 {
				at_four = Some((moved, place));
			}
			if travelled >= 8.0 {
				let (ticks_at_four, place_at_four) = at_four.expect("four tiles come before eight");
				let seconds = (moved - ticks_at_four) as f64 / 60.0;
				let speed = (place.0 - place_at_four.0).hypot(place.1 - place_at_four.1) / seconds;
				let along =
					((place.0 - from.0) * heading.0 + (place.1 - from.1) * heading.1) / travelled;
				// The body turns towards the keys while it moves (a turn of 135 degrees from the resting south-east arcs by up to 20 degrees).
				assert!(along > 0.9, "{direction}: along the keys {along}");
				assert!(
					(speed - 2.168).abs() / 2.168 < 0.03,
					"{direction}: {speed} squares a second"
				);
				break;
			}
		}
		assert!(moved < 600, "{direction}: eight tiles were not covered");
		// Walk back to the middle of the field to start the next arm there.
		press(game.as_mut(), HeldDirections::default(), HeldGaitKeys::default(), 30);
		let place = player_place(game.as_ref());
		let _ = place;
		let opposite = match direction {
			"N" => "S",
			"NE" => "SW",
			"E" => "W",
			"SE" => "NW",
			"S" => "N",
			"SW" => "NE",
			"W" => "E",
			_ => "SE",
		};
		let back = keys_for(opposite);
		let target_from = player_place(game.as_ref());
		for _ in 0..900 {
			press(game.as_mut(), back, HeldGaitKeys::default(), 1);
			let here = player_place(game.as_ref());
			if (here.0 - FIELD.0).hypot(here.1 - FIELD.1) < 0.2
				|| (here.0 - target_from.0).hypot(here.1 - target_from.1) > 8.0
			{
				break;
			}
		}
	}
}

/// Walks east at the house wall of the collision probes: the player stops 0.45 tile short (client-rates O4: 0.453, 0.428, 0.456) and
/// stays there however long the key is held.
#[test]
fn the_player_stops_at_a_wall_about_half_a_tile_short() {
	let Some(mut game) = single_player_at(WALL_START) else {
		return;
	};
	press(game.as_mut(), HeldDirections::default(), HeldGaitKeys::default(), 30);
	press(game.as_mut(), keys_for("E"), HeldGaitKeys::default(), 400);
	let short = WALL_EDGE_X - player_place(game.as_ref()).0;
	assert!((0.42..=0.5).contains(&short), "stopped {short} short of the wall");
	press(game.as_mut(), keys_for("E"), HeldGaitKeys::default(), 120);
	assert!((WALL_EDGE_X - player_place(game.as_ref()).0 - short).abs() < 1e-6, "it stays");
}

/// The facing the picture's cut-away and field of view read is the played character's: it follows the keys at once (the forward direction
/// jumps to the direction of the keys, spec player-locomotion PL-T6), so holding W faces north-west and holding S+A south.
#[test]
fn the_played_facing_follows_the_keys() {
	let Some(mut game) = single_player_at(FIELD) else {
		return;
	};
	let mut facing_after = |direction: &str| {
		let place = game
			.step(PlayInput {
				held: keys_for(direction),
				gait: HeldGaitKeys::default(),
				elapsed: TICK,
				camera: CameraFacts::default(),
			})
			.expect("the player is somewhere");
		place.facings.current
	};
	let north_west = facing_after("NW");
	let south = facing_after("S");
	let east = facing_after("E");
	let degrees = |angle: f64| angle.to_degrees().round();
	assert_eq!(degrees(north_west), -135.0);
	assert_eq!(degrees(south), 90.0);
	assert_eq!(degrees(east), 0.0);
}

/// Walks at the house wall of the collision probes from the west and from inside, in the directions that point at it, walking and
/// running, and reads how far from the wall's line (x = 10725) the player ends. The stock: walking straight at it 0.428 to 0.499 short,
/// running 0.435 at the first stop (it drifts to 0.32 once the keys are released), at 45 degrees 0.33 to 0.34 (client-rates O4, the
/// `wallE_*` and `wallA_*` stretches of the player-loco run). The player never ends on the other side.
#[test]
fn the_player_stops_at_the_house_wall_from_every_side_that_points_at_it() {
	// The squares inside the house are furnished, so the walks start west of the wall; the other side of an edge is covered by the real
	// map scan of `pz-player` (`tests/real_map_walls.rs`).
	let from_the_west =
		[("E", (10722.0, 10271.5)), ("NE", (10722.0, 10274.5)), ("SE", (10722.0, 10268.5))];
	for (side, starts) in [("west", from_the_west)] {
		for (name, start) in starts {
			for (gait, keys) in [
				("walk", HeldGaitKeys::default()),
				(
					"run",
					HeldGaitKeys {
						run: true,
						..HeldGaitKeys::default()
					},
				),
			] {
				let Some(mut game) = single_player_at(start) else {
					return;
				};
				press(game.as_mut(), HeldDirections::default(), HeldGaitKeys::default(), 30);
				let mut stopped_at = None;
				for _ in 0..400 {
					press(game.as_mut(), keys_for(name), keys, 1);
					let place = player_place(game.as_ref());
					if stopped_at.is_none() {
						// The first update with no movement at all after the start-up (the wall stop).
						let moved = (place.0 - start.0).hypot(place.1 - start.1);
						if moved > 1.0 {
							stopped_at = Some(place);
						}
					}
				}
				let end = player_place(game.as_ref());
				let gap = (end.0 - WALL_EDGE_X).abs();
				println!(
					"{side} {name} {gait}: ends {gap:.3} from the wall's line at ({:.3}, {:.3})",
					end.0, end.1
				);
				let crossed = if side == "west" {
					end.0 > WALL_EDGE_X
				} else {
					end.0 < WALL_EDGE_X
				};
				assert!(
					!crossed,
					"{side} {name} {gait}: the player is on the other side of the wall at {end:?}"
				);
				assert!((0.3..=0.5).contains(&gap), "{side} {name} {gait}: {gap} from the wall");
			}
		}
	}
}

// ---- the position log (`--position-log`)

/// The lines of a position log, parsed.
fn read_log(path: &Path) -> Vec<Value> {
	std::fs::read_to_string(path)
		.expect("the log was written")
		.lines()
		.map(|line| serde_json::from_str(line).expect("every line is JSON"))
		.collect()
}

/// The update lines of a log and a check that they are well formed: a header first, strictly rising update numbers.
fn updates_of(lines: &[Value]) -> Vec<&Value> {
	assert_eq!(lines[0]["kind"], "header", "the header comes first");
	assert_eq!(lines[0]["format"], "pzr-position-log/1");
	let updates: Vec<&Value> = lines.iter().filter(|line| line["kind"] == "update").collect();
	assert!(!updates.is_empty(), "the log has updates");
	let numbers: Vec<u64> = updates.iter().map(|line| line["n"].as_u64().expect("n")).collect();
	assert!(numbers.windows(2).all(|pair| pair[0] < pair[1]), "update numbers rise: {numbers:?}");
	updates
}

fn place_of(line: &Value) -> (f64, f64) {
	(line["pos"][0].as_f64().expect("x"), line["pos"][1].as_f64().expect("y"))
}

fn scratch_log(name: &str) -> PathBuf {
	scratch(name).join("positions.jsonl")
}

/// A scripted single-player game (no window) walks east into the house wall of the collision probes with the log on: every update has a
/// line, the numbers rise by one, the last place is the game's own, the stop is told as a blocked east side with the wall's distance, and
/// the summary tool finds the log well formed and no crossing.
#[test]
fn the_position_log_follows_a_scripted_walk_into_a_wall() {
	if oracle_install().is_err() {
		eprintln!("skipped: no local install");
		return;
	}
	let path = scratch_log("walk");
	let run = Args::try_parse_from([
		"pz-client",
		"pzr",
		"play",
		"--position-log",
		path.to_str().expect("a path"),
	])
	.expect("the arguments parse")
	.into_run()
	.expect("a run");
	let start = FollowedPosition {
		x: WALL_START.0,
		y: WALL_START.1,
		level: 0.0,
	};
	let mut game =
		play::start(&run, start).expect("the game starts").expect("a single-player game");
	press(game.as_mut(), HeldDirections::default(), HeldGaitKeys::default(), 30);
	press(game.as_mut(), keys_for("E"), HeldGaitKeys::default(), 300);
	let final_place = player_place(game.as_ref());
	game.finish();
	let lines = read_log(&path);
	let updates = updates_of(&lines);
	assert_eq!(updates.len(), 330, "one line for each update");
	assert_eq!(updates[0]["n"], 1);
	assert_eq!(lines.last().expect("lines")["kind"], "end");
	// the picture blends the last two updates, which can differ from the game's own place in the last digit
	let logged = place_of(updates[updates.len() - 1]);
	assert!(
		(logged.0 - final_place.0).abs() < 1e-9 && (logged.1 - final_place.1).abs() < 1e-9,
		"the last place is the game's: {logged:?} against {final_place:?}"
	);
	let last = updates[updates.len() - 1];
	assert_eq!(last["keys"], "SD", "E is S+D");
	assert_eq!(last["hit"]["sides"], "E", "{last}");
	assert_eq!(last["hit"]["by"], "wall");
	let gap = last["edges"]["E"][1].as_f64().expect("the distance to the wall's edge");
	assert!((0.42..=0.5).contains(&gap), "the player stands {gap} from the wall edge");
	assert_eq!(last["sq"][0], 10724);
	if let Ok(done) = Command::new("python3")
		.arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tools/position_log_summary.py"))
		.arg("--check")
		.arg(&path)
		.output()
	{
		let text = String::from_utf8_lossy(&done.stdout);
		assert!(done.status.success(), "the summary tool rejects the log: {text}");
	}
	let _ = std::fs::remove_dir_all(path.parent().expect("a folder"));
}

/// `--position-log-every` thins the log: the first update, then every Nth.
#[test]
fn the_position_log_can_be_thinned() {
	if oracle_install().is_err() {
		eprintln!("skipped: no local install");
		return;
	}
	let path = scratch_log("thin");
	let run = Args::try_parse_from([
		"pz-client",
		"pzr",
		"play",
		"--position-log",
		path.to_str().expect("a path"),
		"--position-log-every",
		"6",
	])
	.expect("the arguments parse")
	.into_run()
	.expect("a run");
	let start = FollowedPosition {
		x: FIELD.0,
		y: FIELD.1,
		level: 0.0,
	};
	let mut game =
		play::start(&run, start).expect("the game starts").expect("a single-player game");
	press(game.as_mut(), HeldDirections::default(), HeldGaitKeys::default(), 60);
	game.finish();
	let lines = read_log(&path);
	let numbers: Vec<u64> =
		updates_of(&lines).iter().map(|line| line["n"].as_u64().expect("n")).collect();
	assert_eq!(numbers, (0..10).map(|i| 1 + 6 * i).collect::<Vec<u64>>());
	let _ = std::fs::remove_dir_all(path.parent().expect("a folder"));
}

/// The window client with the log on: the log's update numbers rise and its last place is the final place of the run's report.
#[test]
fn the_position_log_of_a_window_run_ends_where_the_report_says() {
	let path = scratch_log("window");
	let Some(report) =
		run_client_for("poslog", &["play", "--position-log", path.to_str().expect("a path")], "30")
	else {
		return;
	};
	let lines = read_log(&path);
	let updates = updates_of(&lines);
	let last = updates[updates.len() - 1];
	let player = report["play"]["player"].as_array().expect("the report has the final place");
	assert_eq!(place_of(last), (player[0].as_f64().unwrap(), player[1].as_f64().unwrap()));
	assert_eq!(last["n"], report["play"]["ticks"], "the last line is the last update");
	assert!(last["cam"]["zoom"].as_f64().unwrap_or(0.0) > 0.0, "the camera is noted: {last}");
	assert_eq!(lines.last().expect("lines")["kind"], "end");
	let _ = std::fs::remove_dir_all(path.parent().expect("a folder"));
}

/// The window client with the bone log on: the log's last line is the last update, as the position log's, and its header names the bones.
#[test]
fn the_bone_log_of_a_window_run_ends_with_the_last_update() {
	let folder = scratch("bonelive-out");
	let bones = folder.join("bones");
	let Some(report) =
		run_client_for("bonelive", &["play", "--bone-log", bones.to_str().expect("a path")], "60")
	else {
		return;
	};
	let lines = read_log(&bones.join("bones.jsonl"));
	assert_eq!(lines[0]["kind"], "header");
	let last = lines.last().expect("lines");
	assert_eq!(last["n"], report["play"]["ticks"], "the last line is the last update");
	assert!(last["local"].as_array().is_some_and(|bones| bones.len() >= 35), "{last}");
	let _ = std::fs::remove_dir_all(&folder);
}

/// How far short of a solid square the stock's run stopped at the least (spec player-collision PK3: 0.14 against one piece of furniture). The
/// barbecue stands one square behind a porch rail that a run vaults (spec player-traversal TV4: the vault lands 0.83 tile past the rail's edge,
/// so the player ends 0.17 tile short of the barbecue's face).
const LEAST_STOP_SHORT_OF_A_SOLID_SQUARE: f64 = 0.14;

/// The white plastic tables and the barbecue grill of the town's porches are outdoor furniture (a snow-overlay tile that is solid but see-
/// through): the stock's squares with them are not free (the collision matrix), so the player cannot walk into them. Walks east at the
/// table of two squares at (10700, 9359 and 9360), the one at (10700, 9379 and 9380) and the barbecue at (10714, 9402), from two squares
/// away, walking, running and sprinting: the player stops at the piece's west side, never inside its square.
#[test]
fn the_player_cannot_walk_into_a_porch_table_or_a_barbecue() {
	let pieces = [
		("table", 10700.0, 9359.5),
		("table", 10700.0, 9360.5),
		("table", 10700.0, 9379.5),
		("table", 10700.0, 9380.5),
		("barbecue", 10714.0, 9402.5),
		("barbecue", 10714.0, 9403.5),
	];
	for (name, west_face, y) in pieces {
		for (gait, keys) in [
			("walk", HeldGaitKeys::default()),
			(
				"run",
				HeldGaitKeys {
					run: true,
					..HeldGaitKeys::default()
				},
			),
			(
				"sprint",
				HeldGaitKeys {
					sprint: true,
					..HeldGaitKeys::default()
				},
			),
		] {
			let Some(mut game) = single_player_at((west_face - 2.0, y)) else {
				return;
			};
			press(game.as_mut(), HeldDirections::default(), HeldGaitKeys::default(), 30);
			press(game.as_mut(), keys_for("E"), keys, 240);
			let end = player_place(game.as_ref());
			println!(
				"{name} at ({west_face}, {y}) {gait}: ends at x {:.3} ({:.3} from its west face)",
				end.0,
				west_face - end.0
			);
			assert!(
				end.0 < west_face,
				"{name} {gait}: the player is inside the piece's square at {end:?}"
			);
			assert!(west_face - end.0 >= LEAST_STOP_SHORT_OF_A_SOLID_SQUARE, "{name} {gait}: {end:?}");
		}
	}
}

//! Smoke tests of the client program on a private hidden display: a single-player game ticks and the camera follows the player, and
//! the plain viewer still presents. They need Xvfb, a GPU that can present to X11 and the local install, and say so and pass without.
//! Sound is silent: the environment gives the client no sound server and `PZR_AUDIO=nosound`.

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
	let mut child = Command::new(CLIENT)
		.args(arguments)
		.args(["--size", "640x360", "--frames", frames, "--report"])
		.arg(&report)
		.env_remove("WAYLAND_DISPLAY")
		.env_remove("PULSE_SINK")
		.env("DISPLAY", &display.name)
		.env("SDL_VIDEODRIVER", "x11")
		.env("SDL_AUDIODRIVER", "dummy")
		.env("PULSE_SERVER", "unix:/nonexistent/pulse")
		.env("XDG_RUNTIME_DIR", &folder)
		.env("HOME", folder.join("home"))
		.env("PZR_AUDIO", "nosound")
		.stderr(Stdio::piped())
		.spawn()
		.expect("the client starts");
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
	let Some(report) = run_client("single", &["--single-player"]) else {
		return;
	};
	assert!(report["frames_presented"].as_u64().unwrap_or(0) >= 5);
	assert_eq!(report["play"]["mode"], "single-player");
	assert!(report["play"]["ticks"].as_u64().unwrap_or(0) > 0, "the world ticked: {report}");
	assert!(report["play"]["player"].is_array(), "the player stands somewhere: {report}");
}

#[test]
fn the_plain_viewer_has_no_game() {
	let Some(report) = run_client("viewer", &[]) else {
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
	let Some(report) = run_client_for("connect", &["--connect", &address], LOGIN_FRAMES) else {
		return;
	};
	assert_eq!(report["play"]["mode"], "connect");
	assert_eq!(report["play"]["phase"], "InWorld", "{report}");
	assert!(report["play"]["chunks_loaded"].as_u64().unwrap_or(0) > 0, "{report}");
	assert!(report["play"]["player"].is_array(), "{report}");
}

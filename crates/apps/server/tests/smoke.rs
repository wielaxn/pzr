//! Smoke tests of the server program: it starts, ticks, logs a client in over UDP, saves and stops cleanly. Each test needs the local
//! install (and the recorded content or the golden save it names) and says so and passes without them.

use std::io::{BufRead, BufReader};
use std::net::SocketAddrV4;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use pz_core::local_config::{oracle_install, repo_root};
use pz_net::replay_content::default_directory;
use pz_net::{Phase, SessionConfig, UdpClient};
use serde_json::Value;

const SERVER: &str = env!("CARGO_BIN_EXE_pz-server");
const HEADLESS_TICKS: u64 = 20;
const LOGIN_TIME: Duration = Duration::from_secs(20);
const STOP_TIME: Duration = Duration::from_secs(10);
const GOLDEN_SAVE: &str = ".local/golden/save/s2/world";

fn can_run() -> bool {
	let ready = oracle_install().is_ok() && default_directory().join("manifest.tsv").exists();
	if !ready {
		eprintln!("skipped: no local install or recorded content");
	}
	ready
}

/// A folder of our own under the system's temporary folder.
fn scratch(name: &str) -> PathBuf {
	let folder = std::env::temp_dir().join(format!("pzr-server-{name}-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&folder);
	std::fs::create_dir_all(&folder).expect("a scratch folder");
	folder
}

fn read_report(path: &Path) -> Value {
	serde_json::from_str(&std::fs::read_to_string(path).expect("the report was written"))
		.expect("the report is JSON")
}

fn copy_folder(
	from: &Path,
	to: &Path,
) {
	std::fs::create_dir_all(to).expect("a folder");
	for entry in std::fs::read_dir(from).expect("a readable folder").flatten() {
		let target = to.join(entry.file_name());
		if entry.path().is_dir() {
			copy_folder(&entry.path(), &target);
		} else {
			std::fs::copy(entry.path(), target).expect("a copied file");
		}
	}
}

#[test]
fn a_headless_run_ticks_exactly_the_asked_number_of_times() {
	if !can_run() {
		return;
	}
	let folder = scratch("headless");
	let report = folder.join("report.json");
	let status = Command::new(SERVER)
		.args(["pzr", "run", "--ticks", &HEADLESS_TICKS.to_string(), "--report"])
		.arg(&report)
		.status()
		.expect("the server starts");
	assert!(status.success());
	assert_eq!(read_report(&report)["server_ticks"], HEADLESS_TICKS);
	let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_save_is_made_at_shutdown() {
	let golden = repo_root().join(GOLDEN_SAVE);
	if !can_run() || !golden.exists() {
		eprintln!("skipped: no golden save");
		return;
	}
	let folder = scratch("save");
	let save = folder.join("world");
	copy_folder(&golden, &save);
	let report = folder.join("report.json");
	let status = Command::new(SERVER)
		.args(["pzr", "run", "--ticks", "5", "--save"])
		.arg(&save)
		.arg("--report")
		.arg(&report)
		.status()
		.expect("the server starts");
	assert!(status.success());
	let report = read_report(&report);
	assert_eq!(report["saves"], 1);
	assert_eq!(report["save_problems"], Value::Array(Vec::new()));
	let _ = std::fs::remove_dir_all(&folder);
}

/// Starts the server on a free port and reads the address it says it listens on.
fn start_listening(report: &Path) -> (Child, SocketAddrV4) {
	let mut child = Command::new(SERVER)
		.args(["-ip", "127.0.0.1", "-port", "0", "pzr", "run", "--report"])
		.arg(report)
		.stdout(Stdio::piped())
		.spawn()
		.expect("the server starts");
	let mut lines = BufReader::new(child.stdout.take().expect("a piped output")).lines();
	let address = loop {
		let line = lines.next().expect("the server says where it listens").expect("a line");
		if let Some(address) = line.strip_prefix("listening ") {
			break address.parse().expect("an address");
		}
	};
	(child, address)
}

/// Plays the client's login script against the server over a real UDP socket until the session is in the world.
fn log_in(server: SocketAddrV4) -> bool {
	let config = SessionConfig::new(server, 7, "smoke", "a-password-field");
	let mut client = UdpClient::connect(config).expect("a client socket");
	let begun = Instant::now();
	while begun.elapsed() < LOGIN_TIME && client.session().phase() != Phase::InWorld {
		client.step();
		std::thread::sleep(Duration::from_millis(2));
	}
	client.session().phase() == Phase::InWorld
}

#[test]
fn a_client_logs_in_over_udp_and_sigterm_stops_the_server_cleanly() {
	if !can_run() {
		return;
	}
	let folder = scratch("serve");
	let report = folder.join("report.json");
	let (mut server, address) = start_listening(&report);
	let in_world = log_in(address);
	let signalled = Command::new("kill").arg("-TERM").arg(server.id().to_string()).status();
	assert!(signalled.expect("kill runs").success());
	let begun = Instant::now();
	let status = loop {
		if let Some(status) = server.try_wait().expect("the server can be waited for") {
			break status;
		}
		if begun.elapsed() > STOP_TIME {
			server.kill().expect("the server can be killed");
			panic!("the server did not stop within {STOP_TIME:?} of SIGTERM");
		}
		std::thread::sleep(Duration::from_millis(20));
	};
	assert!(status.success(), "a clean stop is exit status 0");
	assert!(in_world, "the client did not reach the world");
	let report = read_report(&report);
	assert_eq!(report["entered_world"], 1);
	assert!(report["server_ticks"].as_u64().unwrap_or(0) > 0);
	let _ = std::fs::remove_dir_all(&folder);
}

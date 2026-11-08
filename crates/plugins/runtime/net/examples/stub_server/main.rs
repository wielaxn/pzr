//! `net_stub_server`: the REPLAY STUB server on a UDP port. A vanilla client or the Python bot can log into it and
//! stay connected; there is no world and no simulation behind it (roadmap step 7.2, owner decision 2026-11-05).
//!
//! ```text
//! cargo run -p pz-net --release --example net_stub_server -- --port 27700 --report report.json --events events.jsonl
//! ```
//!
//! Options: `--bind IP` (default 127.0.0.1), `--port P` (default 16261), `--content DIR` (the prepared replay content,
//! default `.local/golden/net_replay`), `--missing-chunk stand-in|not-required|ignore` (default stand-in), `--seconds N`
//! (stop after N seconds; default: run until killed), `--report FILE` (JSON counters, rewritten every second and at the
//! end), `--events FILE` (one JSON line per event), `--max-players N`. It listens on the one address given and
//! talks to nobody else.

use std::fs::File;
use std::io::{self, Write};
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use pz_net::json_report::{event_line, stats_report};
use pz_net::replay_content::default_directory;
use pz_net::server::MissingChunk;
use pz_net::{ReplayContent, ServerHost, ServerOptions};
use serde_json::Value;

const REPORT_EVERY: Duration = Duration::from_secs(1);
/// Longest sleep between polls, so a quiet link still runs the timers promptly.
const IDLE_SLEEP: Duration = Duration::from_millis(2);
const GUID: u64 = 0x0007_5A0F_0000_0001;

struct Options {
	bind: Ipv4Addr,
	port: u16,
	content: PathBuf,
	missing_chunk: MissingChunk,
	seconds: Option<u64>,
	report: Option<PathBuf>,
	events: Option<PathBuf>,
	max_players: Option<usize>,
}

fn parse_options() -> Result<Options, String> {
	let mut options = Options {
		bind: Ipv4Addr::LOCALHOST,
		port: 16261,
		content: default_directory(),
		missing_chunk: MissingChunk::StandIn,
		seconds: None,
		report: None,
		events: None,
		max_players: None,
	};
	let mut args = std::env::args().skip(1);
	while let Some(flag) = args.next() {
		let mut value = || args.next().ok_or(format!("{flag} needs a value"));
		match flag.as_str() {
			"--bind" => options.bind = value()?.parse().map_err(|e| format!("--bind: {e}"))?,
			"--port" => options.port = value()?.parse().map_err(|e| format!("--port: {e}"))?,
			"--content" => options.content = value()?.into(),
			"--missing-chunk" => options.missing_chunk = parse_missing_chunk(&value()?)?,
			"--seconds" => options.seconds = Some(value()?.parse().map_err(|e| format!("{e}"))?),
			"--report" => options.report = Some(value()?.into()),
			"--events" => options.events = Some(value()?.into()),
			"--max-players" => {
				options.max_players = Some(value()?.parse().map_err(|e| format!("{e}"))?)
			}
			other => return Err(format!("unknown option {other}")),
		}
	}
	Ok(options)
}

fn parse_missing_chunk(text: &str) -> Result<MissingChunk, String> {
	match text {
		"stand-in" => Ok(MissingChunk::StandIn),
		"not-required" => Ok(MissingChunk::NotRequired),
		"ignore" => Ok(MissingChunk::Ignore),
		other => Err(format!("--missing-chunk: unknown mode {other}")),
	}
}

fn write_report(
	path: &PathBuf,
	value: &Value,
) -> io::Result<()> {
	let text = serde_json::to_string_pretty(value).map_err(io::Error::other)?;
	let scratch = path.with_extension("tmp");
	std::fs::write(&scratch, text)?;
	std::fs::rename(scratch, path)
}

fn run(options: Options) -> Result<(), String> {
	let content =
		ReplayContent::load(&options.content).map_err(|e| format!("replay content: {e}"))?;
	let bind = SocketAddrV4::new(options.bind, options.port);
	let mut server_options = ServerOptions::new(bind, GUID);
	server_options.missing_chunk = options.missing_chunk;
	if let Some(max) = options.max_players {
		server_options.max_players = max;
	}
	let (mut server, address) = ServerHost::listen(server_options, Box::new(content), bind)
		.map_err(|e| format!("bind {bind}: {e}"))?;
	let SocketAddr::V4(address) = address else {
		return Err("not an IPv4 address".into());
	};
	let mut events = match &options.events {
		Some(path) => Some(File::create(path).map_err(|e| format!("{}: {e}", path.display()))?),
		None => None,
	};
	println!("listening {address}");
	io::stdout().flush().ok();
	let started = Instant::now();
	let deadline = options.seconds.map(|s| started + Duration::from_secs(s));
	let mut last_report = Instant::now();
	loop {
		let received = server.step_socket();
		while let Some(event) = server.pop_event() {
			if let Some(file) = events.as_mut() {
				let line = event_line(started.elapsed().as_millis() as u64, &event);
				let _ = writeln!(file, "{line}");
			}
		}
		let finished = deadline.is_some_and(|d| Instant::now() >= d);
		if let Some(path) = &options.report
			&& (finished || last_report.elapsed() >= REPORT_EVERY)
		{
			let value = stats_report(
				&server.stats(),
				server.client_count(),
				started.elapsed().as_millis() as u64,
			);
			write_report(path, &value).map_err(|e| format!("{}: {e}", path.display()))?;
			last_report = Instant::now();
		}
		if finished {
			return Ok(());
		}
		if received == 0 {
			std::thread::sleep(IDLE_SLEEP);
		}
	}
}

fn main() {
	let result = parse_options().and_then(run);
	if let Err(message) = result {
		eprintln!("net_stub_server: {message}");
		std::process::exit(2);
	}
}

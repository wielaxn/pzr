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

use pz_net::replay_content::default_directory;
use pz_net::server::{MissingChunk, ServerEventKind};
use pz_net::socket::ServerEndpoint;
use pz_net::{ReplayContent, Server, ServerEvent, ServerOptions};
use serde_json::{Value, json};

const REPORT_EVERY: Duration = Duration::from_secs(1);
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

fn event_line(at_ms: u64, event: &ServerEvent) -> Value {
	let mut line = json!({"t_ms": at_ms, "client": event.client.to_string()});
	let (name, details) = describe(&event.kind);
	line["event"] = json!(name);
	if let (Some(map), Value::Object(extra)) = (line.as_object_mut(), details) {
		map.extend(extra);
	}
	line
}

fn describe(kind: &ServerEventKind) -> (&'static str, Value) {
	match kind {
		ServerEventKind::Connected => ("connected", json!({})),
		ServerEventKind::LoginAccepted { user } => ("login_accepted", json!({"user": user})),
		ServerEventKind::LoginDenied { user, reason } => {
			("login_denied", json!({"user": user, "reason": reason}))
		}
		ServerEventKind::PhaseChanged(phase) => ("phase", json!({"phase": format!("{phase:?}")})),
		ServerEventKind::EnteredWorld { user } => ("entered_world", json!({"user": user})),
		ServerEventKind::Unanswered { type_id } => ("unanswered", json!({"type": type_id})),
		ServerEventKind::DecodeError { type_id } => ("decode_error", json!({"type": type_id})),
		ServerEventKind::Unexpected { type_id, why } => {
			("unexpected", json!({"type": type_id, "why": why}))
		}
		ServerEventKind::Left(reason) => ("left", json!({"reason": format!("{reason:?}")})),
	}
}

fn report(server: &Server, elapsed_ms: u64) -> Value {
	let stats = server.stats();
	json!({
		"format": "pzr-net-stub-server/1",
		"elapsed_ms": elapsed_ms,
		"clients_now": server.client_count(),
		"connections": stats.connections,
		"logins_accepted": stats.logins_accepted,
		"logins_denied": stats.logins_denied,
		"entered_world": stats.entered_world,
		"decode_errors": stats.decode_errors,
		"unexpected_total": stats.unexpected_total(),
		"unanswered_total": stats.unanswered_total(),
		"received": stats.received,
		"sent": stats.sent,
		"unanswered": stats.unanswered,
		"unexpected": stats.unexpected,
	})
}

fn write_report(path: &PathBuf, value: &Value) -> io::Result<()> {
	let text = serde_json::to_string_pretty(value).map_err(io::Error::other)?;
	let scratch = path.with_extension("tmp");
	std::fs::write(&scratch, text)?;
	std::fs::rename(scratch, path)
}

fn run(options: Options) -> Result<(), String> {
	let content =
		ReplayContent::load(&options.content).map_err(|e| format!("replay content: {e}"))?;
	let bind = SocketAddrV4::new(options.bind, options.port);
	let mut endpoint = ServerEndpoint::bind(bind).map_err(|e| format!("bind {bind}: {e}"))?;
	let SocketAddr::V4(address) = endpoint.local_addr().map_err(|e| e.to_string())? else {
		return Err("not an IPv4 address".into());
	};
	let mut server_options = ServerOptions::new(address, GUID);
	server_options.missing_chunk = options.missing_chunk;
	if let Some(max) = options.max_players {
		server_options.max_players = max;
	}
	let mut server = Server::new(server_options, Box::new(content), endpoint.now());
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
		endpoint
			.run_for(&mut server, Duration::from_millis(100), |server, event| {
				if let Some(file) = events.as_mut() {
					let line = event_line(started.elapsed().as_millis() as u64, &event);
					let _ = writeln!(file, "{line}");
				}
				let _ = server;
				true
			})
			.map_err(|e| e.to_string())?;
		let finished = deadline.is_some_and(|d| Instant::now() >= d);
		if let Some(path) = &options.report
			&& (finished || last_report.elapsed() >= REPORT_EVERY)
		{
			let value = report(&server, started.elapsed().as_millis() as u64);
			write_report(path, &value).map_err(|e| format!("{}: {e}", path.display()))?;
			last_report = Instant::now();
		}
		if finished {
			return Ok(());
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

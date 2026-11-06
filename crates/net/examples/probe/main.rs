//! Harness probe `net_session_probe`: logs the Rust `ClientSession` into a real server, stays in the world for a
//! few seconds, and writes a JSON report in the shape the harness `net_session` compares with the Python bot's.
//!
//! ```text
//! cargo run -p pz-net --release --example net_session_probe -- --port 27650 --user rsplayer --out report.json
//! ```
//!
//! Options: `--host H` (default 127.0.0.1), `--port P`, `--user NAME`, `--password PW` (default: name + "pw"),
//! `--world-seconds N` (stay this long after entering the world, default 20), `--login-timeout S` (default 120),
//! `--forename`, `--surname`, `--female`, `--out FILE`. It talks to the address given and nothing else.

mod report;

use std::net::{Ipv4Addr, SocketAddrV4};
use std::time::Duration;

use pz_net::session::password::password_field;
use pz_net::socket::UdpEndpoint;
use pz_net::{CharacterSpec, ClientSession, Phase, SessionConfig, SessionEvent};
use report::Report;

struct Options {
	host: Ipv4Addr,
	port: u16,
	user: String,
	password: String,
	world_seconds: u64,
	login_timeout: u64,
	character: CharacterSpec,
	out: Option<String>,
}

fn parse_options() -> Result<Options, String> {
	let mut options = Options {
		host: Ipv4Addr::LOCALHOST,
		port: 0,
		user: String::new(),
		password: String::new(),
		world_seconds: 20,
		login_timeout: 120,
		character: CharacterSpec::new("Bot", "Walker", false),
		out: None,
	};
	let mut args = std::env::args().skip(1);
	while let Some(flag) = args.next() {
		let mut value = || args.next().ok_or(format!("{flag} needs a value"));
		match flag.as_str() {
			"--host" => options.host = value()?.parse().map_err(|e| format!("--host: {e}"))?,
			"--port" => options.port = value()?.parse().map_err(|e| format!("--port: {e}"))?,
			"--user" => options.user = value()?,
			"--password" => options.password = value()?,
			"--world-seconds" => {
				options.world_seconds = value()?.parse().map_err(|e| format!("{e}"))?
			}
			"--login-timeout" => {
				options.login_timeout = value()?.parse().map_err(|e| format!("{e}"))?
			}
			"--forename" => options.character.forename = value()?,
			"--surname" => options.character.surname = value()?,
			"--female" => options.character.female = true,
			"--out" => options.out = Some(value()?),
			other => return Err(format!("unknown option {other}")),
		}
	}
	if options.port == 0 || options.user.is_empty() {
		return Err("--port and --user are required".to_owned());
	}
	if options.password.is_empty() {
		options.password = format!("{}pw", options.user);
	}
	Ok(options)
}

fn main() {
	match run() {
		Ok(()) => {}
		Err(message) => {
			eprintln!("net_session_probe: {message}");
			std::process::exit(1);
		}
	}
}

fn run() -> Result<(), String> {
	let options = parse_options()?;
	let server = SocketAddrV4::new(options.host, options.port);
	let mut endpoint = UdpEndpoint::connect(server).map_err(|e| format!("socket: {e}"))?;
	let guid = u64::from(std::process::id()) << 32 | (endpoint.now() & 0xFFFF_FFFF) | 1;
	let mut config = SessionConfig::new(
		server,
		guid,
		&options.user,
		&password_field(&options.password),
	);
	config.character = options.character.clone();
	let mut session = ClientSession::new(config, endpoint.now());
	let mut report = Report::new(&options.user);

	let login_limit = Duration::from_secs(options.login_timeout);
	let mut entered_at = None;
	let mut finished = false;
	let started = std::time::Instant::now();
	while !finished && started.elapsed() < login_limit + Duration::from_secs(options.world_seconds)
	{
		endpoint
			.run_for(&mut session, Duration::from_millis(50), |_, event| {
				report.on_event(&event);
				!matches!(event, SessionEvent::Denied { .. } | SessionEvent::Closed(_))
			})
			.map_err(|e| format!("socket: {e}"))?;
		if session.phase() == Phase::InWorld && entered_at.is_none() {
			entered_at = Some(std::time::Instant::now());
		}
		finished = matches!(
			session.phase(),
			Phase::Denied | Phase::Kicked | Phase::Closed
		) || entered_at
			.is_some_and(|t| t.elapsed() >= Duration::from_secs(options.world_seconds))
			|| (entered_at.is_none() && started.elapsed() >= login_limit);
	}
	report.finish(&session);
	session.leave(endpoint.now());
	endpoint
		.run_for(&mut session, Duration::from_millis(200), |_, _| true)
		.map_err(|e| format!("socket: {e}"))?;
	let text = serde_json::to_string_pretty(&report.to_json()).map_err(|e| e.to_string())?;
	match &options.out {
		Some(path) => std::fs::write(path, text + "\n").map_err(|e| format!("{path}: {e}"))?,
		None => println!("{text}"),
	}
	Ok(())
}

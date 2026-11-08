//! Harness probe `net_pump_probe`: the Rust client session logs into the server through a simulated link (clean, then lossy), in
//! simulated time, and the probe writes what the server sent and did: every event with its time, the counters, and a digest of every
//! datagram that crossed the link in either direction.
//!
//! Nothing here reads a clock or a socket, so two builds of the server give the same file when they send the same bytes at the same
//! times. The lines that depend on the server's type are in `server_side`.
//!
//! ```text
//! cargo run -p pz-net --release --example net_pump_probe -- --out report.json
//! ```
//!
//! The recorded content is class B data under `.local/golden/net_replay`; without it the probe writes `blocked.json` instead.

use std::collections::VecDeque;
use std::net::{Ipv4Addr, SocketAddrV4};
use std::path::PathBuf;

use pz_net::replay_content::default_directory;
use pz_net::{
	ClientSession, Millis, Phase, ReplayContent, ServerEvent, ServerOptions, SessionConfig,
};
use serde_json::{Value, json};

const SERVER: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::new(127, 0, 0, 1), 16261);
const CLIENT: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::new(127, 0, 0, 1), 50001);
const SERVER_GUID: u64 = 99;
const CLIENT_GUID: u64 = 5;
/// How long each run lasts in simulated time: the login, the chunks, then a stay in the world.
const RUN_MILLIS: Millis = 45_000;
/// The time after which the client leaves, to see the server free the account.
const LEAVE_AT: Millis = 40_000;
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

mod server_side {
	//! The server as the probe drives it.
	use super::*;
	use pz_net::ServerHost;

	pub type Host = ServerHost;

	pub fn start(
		options: ServerOptions,
		content: ReplayContent,
	) -> Host {
		ServerHost::new(options, Box::new(content), 0).expect("the net plugin plans")
	}

	pub fn receive(
		host: &mut Host,
		_now: Millis,
		from: SocketAddrV4,
		bytes: &[u8],
	) {
		host.handle_datagram(from, bytes);
	}

	pub fn online_count(host: &Host) -> usize {
		host.online_count()
	}
}
use server_side::{online_count, receive, start};

/// A one-way pipe that applies a rule to each datagram: how many copies arrive, and after how long.
struct Pipe {
	in_flight: VecDeque<(Millis, Vec<u8>)>,
	sent: u64,
	rule: fn(u64) -> Vec<Millis>,
}

impl Pipe {
	fn new(rule: fn(u64) -> Vec<Millis>) -> Self {
		Self {
			in_flight: VecDeque::new(),
			sent: 0,
			rule,
		}
	}

	fn put(
		&mut self,
		now: Millis,
		datagram: Vec<u8>,
	) {
		for delay in (self.rule)(self.sent) {
			self.in_flight.push_back((now + delay, datagram.clone()));
		}
		self.sent += 1;
	}

	fn take_due(
		&mut self,
		now: Millis,
	) -> Vec<Vec<u8>> {
		let (due, later): (Vec<_>, Vec<_>) =
			self.in_flight.drain(..).partition(|(at, _)| *at <= now);
		self.in_flight = later.into();
		due.into_iter().map(|(_, datagram)| datagram).collect()
	}
}

fn clean(_: u64) -> Vec<Millis> {
	vec![1]
}

/// Loses about a third of the datagrams, delivers about an eighth twice, and delays about a tenth by 30 ms so they are overtaken.
fn rough(n: u64) -> Vec<Millis> {
	let roll = (n.wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 58) as u32;
	match roll {
		0..=20 => vec![],
		21..=28 => vec![1, 4],
		29..=34 => vec![30],
		_ => vec![1],
	}
}

/// A digest of everything that crossed the link, with the time and the direction of each datagram.
struct Wire {
	digest: u64,
	datagrams: u64,
	bytes: u64,
}

impl Wire {
	fn new() -> Self {
		Self {
			digest: FNV_OFFSET,
			datagrams: 0,
			bytes: 0,
		}
	}

	fn note(
		&mut self,
		now: Millis,
		towards_server: bool,
		datagram: &[u8],
	) {
		let header = now.to_le_bytes().into_iter().chain([u8::from(towards_server)]);
		for byte in header.chain(datagram.iter().copied()) {
			self.digest = (self.digest ^ u64::from(byte)).wrapping_mul(FNV_PRIME);
		}
		self.datagrams += 1;
		self.bytes += datagram.len() as u64;
	}
}

fn run_one(
	name: &str,
	rule: fn(u64) -> Vec<Millis>,
	content: ReplayContent,
) -> Value {
	let mut server = start(ServerOptions::new(SERVER, SERVER_GUID), content);
	let config = SessionConfig::new(SERVER, CLIENT_GUID, "ann", "a-password-field");
	let mut client = ClientSession::new(config, 0);
	let (mut to_server, mut to_client) = (Pipe::new(rule), Pipe::new(rule));
	let (mut wire, mut events) = (Wire::new(), Vec::<(Millis, ServerEvent)>::new());
	let mut entered_at = None;
	for now in 1..=RUN_MILLIS {
		for datagram in to_server.take_due(now) {
			receive(&mut server, now, CLIENT, &datagram);
		}
		for datagram in to_client.take_due(now) {
			client.handle_datagram(now, &datagram);
		}
		client.update(now);
		server.update(now);
		if now == LEAVE_AT {
			client.leave(now);
		}
		while let Some(datagram) = client.pop_datagram() {
			wire.note(now, true, &datagram);
			to_server.put(now, datagram);
		}
		while let Some((_, datagram)) = server.pop_datagram() {
			wire.note(now, false, &datagram);
			to_client.put(now, datagram);
		}
		while let Some(event) = server.pop_event() {
			events.push((now, event));
		}
		while client.pop_event().is_some() {}
		if client.phase() == Phase::InWorld && entered_at.is_none() {
			entered_at = Some(now);
		}
	}
	let stats = server.stats();
	json!({
		"run": name,
		"client_phase": format!("{:?}", client.phase()),
		"client_entered_world_at_ms": entered_at,
		"client_chunks_loaded": client.chunks_loaded(),
		"client_packets_by_type": client.packet_counts().by_type,
		"client_packets_failed": client.packet_counts().failed,
		"datagrams": wire.datagrams,
		"datagram_bytes": wire.bytes,
		"wire_digest": format!("{:016x}", wire.digest),
		"server_events": events.iter().map(|(at, event)| format!("{at} {} {:?}", event.client, event.kind)).collect::<Vec<_>>(),
		"server_stats": format!("{stats:?}"),
		"server_clients_at_end": server.client_count(),
		"server_users_online_at_end": online_count(&server),
	})
}

fn out_directory() -> Result<PathBuf, String> {
	let mut args = std::env::args().skip(1);
	while let Some(flag) = args.next() {
		if flag == "--out" {
			return args.next().map(PathBuf::from).ok_or_else(|| "--out needs a value".to_owned());
		}
	}
	Err("--out DIR is required".to_owned())
}

fn main() {
	let result = out_directory().and_then(|out| {
		std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
		match ReplayContent::load(&default_directory()) {
			Ok(content) => {
				let runs = [("clean", clean as fn(u64) -> Vec<Millis>), ("rough", rough)];
				let reports: Vec<Value> =
					runs.iter().map(|(name, rule)| run_one(name, *rule, content.clone())).collect();
				let text = serde_json::to_string_pretty(
					&json!({"format": "pzr-net-pump/1", "runs": reports}),
				)
				.map_err(|e| e.to_string())?;
				std::fs::write(out.join("pump_report.json"), text + "\n").map_err(|e| e.to_string())
			}
			Err(error) => {
				let reason =
					format!("no replay content under {}: {error}", default_directory().display());
				std::fs::write(
					out.join("blocked.json"),
					json!({"reason": reason}).to_string() + "\n",
				)
				.map_err(|e| e.to_string())
			}
		}
	});
	if let Err(message) = result {
		eprintln!("net_pump_probe: {message}");
		std::process::exit(2);
	}
}

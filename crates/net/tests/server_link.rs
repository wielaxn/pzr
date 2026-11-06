//! The Rust `ClientSession` logs into the Rust `Server` through a simulated link, clean and lossy (owner decision
//! 2026-11-05: a vanilla-compatible server early, with no game logic). The made-up world runs everywhere; the recorded
//! content (`.local/golden/net_replay`, prepared by `tools/protocol/replay_content.py`) is used when it is there.

mod common;

use std::net::{Ipv4Addr, SocketAddrV4};

use common::link::{Pipe, clean, rough};
use common::synthetic;
use pz_net::replay_content::default_directory;
use pz_net::server::{LeftReason, ServerEventKind};
use pz_net::{
	ClientSession, Millis, Phase, ReplayContent, Server, ServerEvent, ServerOptions, SessionConfig,
	SessionEvent,
};

const SERVER: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::new(127, 0, 0, 1), 16261);
const CLIENT: SocketAddrV4 = SocketAddrV4::new(Ipv4Addr::new(127, 0, 0, 1), 50001);

struct World {
	client: ClientSession,
	server: Server,
	to_server: Pipe,
	to_client: Pipe,
	now: Millis,
	client_events: Vec<SessionEvent>,
	server_events: Vec<ServerEvent>,
}

impl World {
	fn new(rule: fn(u64) -> Vec<Millis>, content: ReplayContent, config: SessionConfig) -> Self {
		let options = ServerOptions::new(SERVER, 99);
		Self {
			client: ClientSession::new(config, 0),
			server: Server::new(options, Box::new(content), 0),
			to_server: Pipe::new(rule),
			to_client: Pipe::new(rule),
			now: 0,
			client_events: Vec::new(),
			server_events: Vec::new(),
		}
	}

	fn run(&mut self, milliseconds: Millis) {
		for _ in 0..milliseconds {
			self.now += 1;
			for datagram in self.to_server.take_due(self.now) {
				self.server.handle_datagram(self.now, CLIENT, &datagram);
			}
			for datagram in self.to_client.take_due(self.now) {
				self.client.handle_datagram(self.now, &datagram);
			}
			self.client.update(self.now);
			self.server.update(self.now);
			while let Some(datagram) = self.client.pop_datagram() {
				self.to_server.put(self.now, datagram);
			}
			while let Some((to, datagram)) = self.server.pop_datagram() {
				assert_eq!(to, CLIENT);
				self.to_client.put(self.now, datagram);
			}
			while let Some(event) = self.client.pop_event() {
				self.client_events.push(event);
			}
			while let Some(event) = self.server.pop_event() {
				self.server_events.push(event);
			}
		}
	}

	fn run_until(&mut self, limit: Millis, done: impl Fn(&World) -> bool) {
		let end = self.now + limit;
		while self.now < end && !done(self) {
			self.run(10);
		}
	}

	fn server_saw(&self, wanted: impl Fn(&ServerEventKind) -> bool) -> bool {
		self.server_events.iter().any(|e| wanted(&e.kind))
	}
}

fn config(user: &str, version: &str) -> SessionConfig {
	let mut config = SessionConfig::new(SERVER, 5, user, "a-password-field");
	config.client_version = version.to_owned();
	config
}

fn recorded_content() -> Option<ReplayContent> {
	ReplayContent::load(&default_directory()).ok()
}

fn in_world(world: &World) -> bool {
	world.client.phase() == Phase::InWorld
}

fn assert_clean_session(world: &World) {
	let counts = world.client.packet_counts();
	assert_eq!(counts.failed, 0, "the client decoded every packet");
	let stats = world.server.stats();
	assert_eq!(stats.decode_errors, 0, "the server decoded every packet");
	assert_eq!(
		stats.unexpected_total(),
		0,
		"unexpected: {:?}",
		stats.unexpected
	);
}

#[test]
fn the_client_session_reaches_the_world_through_a_clean_link() {
	let mut world = World::new(clean, synthetic::content(), config("ann", "42.22.0"));
	world.run_until(5_000, in_world);
	assert_eq!(world.client.phase(), Phase::InWorld);
	assert_eq!(world.client.spawn(), Some(synthetic::SPAWN));
	assert!(world.server_saw(|k| matches!(k, ServerEventKind::EnteredWorld { .. })));
	assert_eq!(
		world.client.regions().len(),
		0,
		"the synthetic regions have no name"
	);
	assert!(world.client.online_id().is_some());
}

#[test]
fn every_chunk_the_client_asks_for_arrives_through_a_lossy_link() {
	let mut world = World::new(rough, synthetic::content(), config("ann", "42.22.0"));
	world.run_until(30_000, |w| in_world(w) && w.client.chunks_loaded() >= 169);
	assert_eq!(world.client.phase(), Phase::InWorld);
	assert_eq!(
		world.client.chunks_loaded(),
		169,
		"13 x 13 chunks around the spawn"
	);
	assert_clean_session(&world);
}

#[test]
fn the_session_stays_connected_for_thirty_seconds_in_the_world() {
	let mut world = World::new(rough, synthetic::content(), config("ann", "42.22.0"));
	world.run_until(30_000, in_world);
	let entered = world.now;
	world.run(30_000);
	assert_eq!(world.client.phase(), Phase::InWorld);
	assert!(world.now - entered >= 30_000);
	assert!(!world.server_saw(|k| matches!(k, ServerEventKind::Left(_))));
	assert_clean_session(&world);
	let received = &world.client.packet_counts().by_type;
	assert!(
		received.get(&106).copied().unwrap_or(0) >= 3,
		"clock sync every 10 s: {received:?}"
	);
	assert!(
		received.get(&169).copied().unwrap_or(0) >= 50,
		"health every 0.5 s: {received:?}"
	);
	let position = world.server.session(CLIENT).and_then(|s| s.position());
	assert!(position.is_some(), "the server follows the player updates");
}

#[test]
fn a_client_with_the_wrong_version_is_refused_and_removed() {
	let mut world = World::new(clean, synthetic::content(), config("ann", "41.78.16"));
	world.run(3_000);
	let denied = world.client_events.iter().find_map(|e| match e {
		SessionEvent::Denied { reason } => Some(reason.clone()),
		_ => None,
	});
	assert_eq!(
		denied.as_deref(),
		Some("ClientVersionMismatch##41.78.16##42.22.0")
	);
	assert!(world.client_events.iter().any(|e| matches!(
		e,
		SessionEvent::Closed(pz_net::session::CloseReason::ServerClosed)
	)));
	assert!(world.server_saw(|k| matches!(k, ServerEventKind::Left(LeftReason::Removed))));
	assert_eq!(world.server.client_count(), 0);
}

#[test]
fn a_client_that_leaves_frees_its_user_name() {
	let mut world = World::new(clean, synthetic::content(), config("ann", "42.22.0"));
	world.run_until(5_000, in_world);
	assert_eq!(world.server.accounts().online_count(), 1);
	world.client.leave(world.now);
	world.run(500);
	assert!(world.server_saw(|k| matches!(k, ServerEventKind::Left(LeftReason::Disconnected))));
	assert_eq!(world.server.accounts().online_count(), 0);
}

#[test]
fn recorded_content_logs_the_client_in_and_the_details_decode() {
	let Some(content) = recorded_content() else {
		eprintln!("skipped: no prepared replay content under .local/golden/net_replay");
		return;
	};
	let mut world = World::new(rough, content, config("ann", "42.22.0"));
	world.run_until(60_000, |w| in_world(w) && w.client.chunks_loaded() >= 169);
	assert_eq!(world.client.phase(), Phase::InWorld);
	assert_eq!(world.client.regions().len(), 4, "four spawn regions");
	let details = world
		.client
		.details()
		.expect("the connection details decode");
	assert_eq!(
		details.options.0.len(),
		137,
		"137 server options (spec L4.11)"
	);
	assert_eq!(world.client.spawn(), Some((10776.5, 9764.5, 0.0)));
	assert_eq!(world.client.chunks_loaded(), 169);
	assert_clean_session(&world);
}

//! A session with a server: the login of `pz-net`'s UDP client, the local player the keys walk in a world of the client's own, and the
//! camera following it.
//!
//! The client owns its player's place (spec simulation-ownership P1): the player is simulated here, by the same systems as a
//! single-player game's (the gaits, the squares of the install's map that stop it, the animation), and the session only reports where
//! it stands and how it moves; the server checks the speed. What the window shows is still the world of the install drawn from the
//! files, not the chunks the server sent: the session counts them (the report says how many) and nothing draws from them yet. The other
//! players, the zombies and the items of the server are not shown.

use std::net::SocketAddrV4;

use pz_net::session::password::password_field;
use pz_net::{Phase, PlayerReport, SessionConfig, SessionEvent, UdpClient};
use pz_render_shared::ecs::resources::played_body::PlayedBody;
use pz_render_shared::projection::FollowedPosition;

use crate::args::ClientRun;
use crate::play::connected_world::{build_connected_runner, client_tick_rate};
use crate::play::played_player::{PlayedPlayer, PlayerMotion};
use crate::play::{Play, PlayInput, PlayedPlace};
use crate::types::play_summary::PlaySummary;

/// A login, the world of the client, and the player the keys walk in it.
pub struct Connected {
	client: UdpClient,
	/// The world, until the login puts the player in it.
	world: Option<pz_entities::Runner>,
	run: ClientRun,
	played: Option<PlayedPlayer>,
}

impl Connected {
	/// Builds the world of the client and opens the socket; the login starts with the frames.
	pub fn start(
		run: &ClientRun,
		server: SocketAddrV4,
	) -> Result<Connected, String> {
		// the world first: it takes seconds, and the login's timers start with the socket
		let world = build_connected_runner(run)?;
		let config = SessionConfig::new(
			server,
			guid_for_this_connection(),
			&run.user,
			&password_field(&run.password),
		);
		Ok(Connected {
			client: UdpClient::connect(config)?,
			world: Some(world),
			run: run.clone(),
			played: None,
		})
	}

	/// Puts the player into the world at the place the server gave it, the first time the session is in the world.
	fn enter_world(&mut self) -> Result<(), String> {
		let Some(world) = self.world.take() else {
			return Ok(());
		};
		let (x, y, level) = self.client.session().position();
		let at = FollowedPosition {
			x,
			y,
			level,
		};
		let tick_rate = client_tick_rate();
		self.played = Some(PlayedPlayer::start(world, &self.run, at, tick_rate)?);
		Ok(())
	}

	/// Tells the session where the simulated player stands and how it moves.
	fn report(
		&mut self,
		motion: PlayerMotion,
	) {
		self.client.session_mut().report_player(PlayerReport {
			x: motion.at.x,
			y: motion.at.y,
			z: motion.at.level,
			facing: motion.facing,
			move_direction: motion.facing,
			moving: motion.moving,
			speed: motion.speed,
			running: motion.running,
			sprinting: motion.sprinting,
			walk_speed_variable: motion.walk_variable,
			walk_injury: motion.walk_injury,
		});
	}
}

impl Play for Connected {
	fn step(
		&mut self,
		input: PlayInput,
	) -> Option<PlayedPlace> {
		for event in self.client.step_walking(Some(input.elapsed)) {
			if let SessionEvent::PhaseChanged(phase) = event {
				eprintln!("net: {phase:?}");
			}
		}
		if self.client.session().phase() != Phase::InWorld {
			return None;
		}
		if let Err(why) = self.enter_world() {
			eprintln!("ERROR: {why}");
			return None;
		}
		let shown = self.played.as_mut()?.step(&input)?;
		let motion = self.played.as_ref()?.motion()?;
		self.report(motion);
		Some(shown)
	}

	fn played_body(&self) -> Option<PlayedBody> {
		self.played.as_ref().map(PlayedPlayer::played_body)
	}

	fn summary(&self) -> serde_json::Value {
		let session = self.client.session();
		let (x, y, level) = session.position();
		PlaySummary {
			mode: "connect",
			ticks: self.client.datagrams_sent(),
			player: (session.phase() == Phase::InWorld).then_some([x, y, level]),
			phase: Some(format!("{:?}", session.phase())),
			chunks_loaded: session.chunks_loaded(),
		}
		.to_json()
	}

	fn trace_note(&self) -> Option<String> {
		let session = self.client.session();
		Some(format!(
			"now_ms={} moving={} datagrams={}",
			self.client.now(),
			session.is_walking(),
			self.client.datagrams_sent()
		))
	}

	fn finish(&mut self) {
		if let Some(played) = self.played.as_mut() {
			played.finish();
		}
		self.client.leave();
	}
}

/// A number that names this connection: the time of day in nanoseconds mixed with the process id.
fn guid_for_this_connection() -> u64 {
	let nanos = std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map_or(0, |since| since.as_nanos() as u64);
	nanos ^ (u64::from(std::process::id()) << 32)
}

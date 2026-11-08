//! A session with a server: the login of `pz-net`'s UDP client, the keys walking the player the server holds, and the camera following it.
//!
//! What the window shows is still the world of the install drawn from the files, not the chunks the server sent: the session counts them
//! (the report says how many) and nothing draws from them yet. The other players, the zombies and the items of the server are not shown.

use std::net::SocketAddrV4;

use pz_actors::walk::{WALK_SQUARES_PER_SECOND, walk_step};
use pz_camera::logic::camera::HeldDirections;
use pz_net::session::password::password_field;
use pz_net::{Phase, SessionConfig, SessionEvent, UdpClient};
use pz_render_shared::projection::FollowedPosition;

use crate::args::ClientRun;
use crate::play::{Play, PlayInput};
use crate::types::play_summary::PlaySummary;

/// How far ahead of the player, in seconds of walking, a held key sets the destination.
const WALK_AHEAD_SECONDS: f64 = 1.0;

/// A login and the keys that walk the player.
pub struct Connected {
	client: UdpClient,
	was_walking: bool,
}

impl Connected {
	/// Opens the socket and starts the login; the answers come in the frames that follow.
	pub fn start(
		run: &ClientRun,
		server: SocketAddrV4,
	) -> Result<Connected, String> {
		let mut config = SessionConfig::new(
			server,
			guid_for_this_connection(),
			&run.user,
			&password_field(&run.password),
		);
		config.walk_speed = WALK_SQUARES_PER_SECOND;
		Ok(Connected {
			client: UdpClient::connect(config)?,
			was_walking: false,
		})
	}

	/// Sets the walk the held keys ask for: toward the place a second of walking away, or standing when nothing is held.
	fn walk(
		&mut self,
		held: HeldDirections,
	) {
		let direction = held.world_direction();
		let walking = direction != (0.0, 0.0);
		let session = self.client.session_mut();
		if walking {
			let (east, south) = walk_step(direction, WALK_AHEAD_SECONDS);
			let (x, y, _) = session.position();
			session.walk_to(x + east, y + south);
		} else if self.was_walking {
			session.stand();
		}
		self.was_walking = walking;
	}
}

impl Play for Connected {
	fn step(
		&mut self,
		input: PlayInput,
	) -> Option<FollowedPosition> {
		for event in self.client.step() {
			if let SessionEvent::PhaseChanged(phase) = event {
				eprintln!("net: {phase:?}");
			}
		}
		if self.client.session().phase() != Phase::InWorld {
			return None;
		}
		self.walk(input.held);
		let (x, y, level) = self.client.session().position();
		Some(FollowedPosition {
			x,
			y,
			level,
		})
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

	fn finish(&mut self) {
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

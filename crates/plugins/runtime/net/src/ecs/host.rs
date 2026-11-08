//! A headless host for the net plugin: an app with the plugin and nothing else, driven datagram by datagram on a clock the caller gives.
//!
//! Tests, the replay probe and the stub server use it, so the pump they run is the one a full server runs.

use std::io;
use std::net::{SocketAddr, SocketAddrV4};

use pz_entities::{App, PlanError, Runner};
use pz_stages::SimStage;

use crate::backend::socket::UdpSocketHandle;
use crate::ecs::components::{ClientAddress, PlayerPosition};
use crate::ecs::plugin::NetPlugin;
use crate::ecs::resources::datagrams::{Datagram, Datagrams};
use crate::ecs::resources::net_clock::NetClock;
use crate::ecs::resources::net_events::NetEvents;
use crate::types::account_book::AccountBook;
use crate::types::clock::Millis;
use crate::types::content::ServerContent;
use crate::types::events::{ServerEvent, ServerStats};
use crate::types::options::ServerOptions;

/// The `Net` stage's chain of systems run on its own.
pub struct ServerHost {
	runner: Runner,
}

impl ServerHost {
	/// A server with no socket, which starts its world clock at `now`: the caller moves datagrams in and out itself.
	pub fn new(
		options: ServerOptions,
		content: Box<dyn ServerContent>,
		now: Millis,
	) -> Result<Self, PlanError> {
		let mut app = App::new(&SimStage::ALL);
		app.add_plugin(NetPlugin::new(options, content, now));
		Ok(Self {
			runner: app.finish()?,
		})
	}

	/// A host over an app that was built with the net plugin (and whatever else the server runs): the app's own run loop ticks it, and the
	/// host moves the clock, the socket and the events.
	pub fn over(runner: Runner) -> Self {
		Self {
			runner,
		}
	}

	/// A server on a UDP socket bound to `local` (port 0 picks a free port), whose world clock starts when the socket is made. Returns the
	/// address it listens on.
	///
	/// The port is a resource the plugin always inserts, empty until the socket is attached, so the socket systems see it whenever it comes.
	pub fn listen(
		mut options: ServerOptions,
		content: Box<dyn ServerContent>,
		local: SocketAddrV4,
	) -> io::Result<(Self, SocketAddr)> {
		let socket = UdpSocketHandle::bind(local)?;
		let address = socket.local_addr()?;
		if let SocketAddr::V4(local) = address {
			options.address = local;
		}
		let mut host = Self::new(options, content, socket.now())
			.map_err(|error| io::Error::other(format!("{error:?}")))?;
		host.attach(socket);
		Ok((host, address))
	}

	/// Puts a bound socket in the app's port: from the next tick the pump reads datagrams from it and sends the outbox on it.
	pub fn attach(
		&mut self,
		socket: UdpSocketHandle,
	) {
		if let Some(mut datagrams) = self.runner.resources.write::<Datagrams>() {
			datagrams.port = Some(socket);
		}
	}

	/// Milliseconds since the socket was bound, when there is one.
	pub fn socket_now(&self) -> Option<Millis> {
		self.runner.resources.read::<Datagrams>()?.port.as_ref().map(UdpSocketHandle::now)
	}

	/// Puts one UDP payload received from `from` where the next tick reads it.
	pub fn handle_datagram(
		&mut self,
		from: SocketAddrV4,
		bytes: &[u8],
	) {
		if let Some(mut datagrams) = self.runner.resources.write::<Datagrams>() {
			datagrams.inbox.push((from, bytes.to_vec()));
		}
	}

	/// Runs one tick of the pump at `now`.
	pub fn update(
		&mut self,
		now: Millis,
	) {
		self.set_clock(now);
		self.runner.tick();
	}

	/// Sets the time the next tick's net systems run at.
	pub fn set_clock(
		&mut self,
		now: Millis,
	) {
		if let Some(mut clock) = self.runner.resources.write::<NetClock>() {
			clock.0 = now;
		}
	}

	/// Runs one tick on the socket's clock: the datagrams waiting on it are read and what the link made is sent. Returns how many game
	/// packets clients sent in that tick, so a loop can sleep when it is idle.
	pub fn step_socket(&mut self) -> u64 {
		let before = self.stats().received.values().sum::<u64>();
		let now = self.socket_now().unwrap_or(0);
		self.update(now);
		self.stats().received.values().sum::<u64>() - before
	}

	/// The next datagram to put on the wire, with its destination.
	pub fn pop_datagram(&mut self) -> Option<Datagram> {
		self.runner.resources.write::<Datagrams>()?.outbox.pop_front()
	}

	/// The next event, oldest first.
	pub fn pop_event(&mut self) -> Option<ServerEvent> {
		self.runner.resources.write::<NetEvents>()?.pop()
	}

	/// Counters so far.
	pub fn stats(&self) -> ServerStats {
		self.runner
			.resources
			.read::<NetEvents>()
			.map(|events| events.stats().clone())
			.unwrap_or_default()
	}

	/// Clients with a session now.
	pub fn client_count(&self) -> usize {
		self.runner.world.query::<&ClientAddress>().iter().count()
	}

	/// Users connected now.
	pub fn online_count(&self) -> usize {
		self.runner.resources.read::<AccountBook>().map_or(0, |accounts| accounts.online_count())
	}

	/// The position of a client's player as its last update reported it.
	pub fn position(
		&self,
		client: SocketAddrV4,
	) -> Option<(f32, f32, f32)> {
		let mut query = self.runner.world.query::<(&ClientAddress, &PlayerPosition)>();
		query.iter().find(|(address, _)| address.0 == client).and_then(|(_, position)| position.0)
	}

	/// The runner, for tests that look at the plan or the resources.
	pub fn runner(&self) -> &Runner {
		&self.runner
	}

	/// The runner, for a run loop that ticks the whole app itself.
	pub fn runner_mut(&mut self) -> &mut Runner {
		&mut self.runner
	}
}

//! The wiring of a run: the net socket, the Lua host, the loop of `pz-time` with a few hooks, and the report.

use std::io::{self, Write};
use std::net::{SocketAddr, SocketAddrV4};
use std::time::Duration;

use pz_entities::Runner;
use pz_lua_api::LuaHost;
use pz_net::replay_content::default_directory;
use pz_net::socket::UdpSocketHandle;
use pz_net::{EventLog, ReplayContent, ReportFile, ServerHost, ServerOptions};
use pz_persistence::{SaveReport, save_now};
use pz_time::{Driven, RealTime, Signals, run_real_time, run_ticks};
use serde_json::json;

use crate::args::Options;
use crate::simulation::{NetSetup, build_simulation};

/// A name for this server in the offline handshake (any value works).
const GUID: u64 = 0x0007_5A0F_0000_0001;
/// Whole ticks one pass may run to catch up; the rest of a long stall is dropped.
const MAX_CATCH_UP: u32 = 5;
/// One tick of a headless run is this many simulated milliseconds on the net clock (the server rate is 10 a second).
const HEADLESS_MILLIS_PER_TICK: u64 = 100;

/// What a run did.
#[derive(Debug, Clone, Default)]
pub struct Summary {
	pub ticks: u64,
	pub saves: u32,
	pub clients_seen: u64,
	pub lua_files_loaded: Option<usize>,
	/// Problems found in the save while opening it.
	pub save_problems: Vec<String>,
}

/// The hooks of the server's loops: the net plugin's clock, the event log and the report.
struct ServerHooks {
	host: ServerHost,
	events: EventLog,
	report: ReportFile,
	summary: Summary,
}

impl ServerHooks {
	fn write_report(&mut self) {
		self.summary.ticks = self.host.runner().ticks();
		self.summary.saves =
			self.host.runner().resources.read::<SaveReport>().map_or(0, |report| report.saves);
		self.summary.clients_seen = self.host.stats().connections;
		let extra = json!({
			"server_ticks": self.summary.ticks,
			"saves": self.summary.saves,
			"lua_files_loaded": self.summary.lua_files_loaded,
			"save_problems": self.summary.save_problems,
		});
		if let Err(why) = self.report.write(&self.host, extra) {
			eprintln!("pz-server: {why}");
		}
	}
}

impl Driven for ServerHooks {
	fn runner_mut(&mut self) -> &mut Runner {
		self.host.runner_mut()
	}

	fn before_frame(
		&mut self,
		simulated_millis: Option<u64>,
	) {
		let now = simulated_millis.or_else(|| self.host.socket_now()).unwrap_or(0);
		self.host.set_clock(now);
	}

	fn after_frame(&mut self) {
		self.events.write_pending(&mut self.host);
	}

	fn each_second(&mut self) {
		self.write_report();
	}
}

/// Builds the server from the options and runs it until the signals say stop, the time is up or the ticks are run.
pub fn serve(
	options: &Options,
	signals: &Signals,
) -> Result<Summary, String> {
	let content = ReplayContent::load(&options.content.clone().unwrap_or_else(default_directory))
		.map_err(|why| format!("replay content: {why}"))?;
	let (socket, address) = open_socket(options)?;
	let mut net_options = ServerOptions::new(address, GUID);
	net_options.missing_chunk = options.missing_chunk;
	if let Some(max) = options.max_players {
		net_options.max_players = max;
	}
	let net = NetSetup {
		options: net_options,
		content: Box::new(content),
		started: socket.as_ref().map_or(0, UdpSocketHandle::now),
	};
	let mut setup = options.setup.clone();
	setup.save_flag = Some(signals.save_flag());
	let simulation = build_simulation(&setup, Some(net), |_| {})?;
	let lua = if setup.lua {
		Some(LuaHost::boot(&setup.install, setup.lua_list.as_deref())?)
	} else {
		None
	};
	let mut host = ServerHost::over(simulation.runner);
	if let Some(socket) = socket {
		host.attach(socket);
		println!("listening {address}");
		io::stdout().flush().ok();
	}
	let mut hooks = ServerHooks {
		host,
		events: EventLog::open(options.events.as_deref())?,
		report: ReportFile::new(options.report.clone()),
		summary: Summary {
			save_problems: simulation.problems,
			lua_files_loaded: lua.as_ref().map(|lua| lua.report().loaded()),
			..Summary::default()
		},
	};
	// pzr:dev D049 the net pump runs once per server tick (10 a second); the stub example polled its socket every 2 milliseconds
	match options.ticks {
		Some(ticks) => run_ticks(&mut hooks, ticks, HEADLESS_MILLIS_PER_TICK),
		None => run_real_time(
			&mut hooks,
			RealTime {
				tick_rate: f64::from(setup.mode.tick_rate().per_second()),
				max_catch_up: MAX_CATCH_UP,
				deadline: options.seconds.map(Duration::from_secs_f64),
			},
			signals,
		),
	}
	if setup.save.is_some() {
		save_now(hooks.host.runner_mut());
	}
	hooks.write_report();
	Ok(hooks.summary)
}

/// The UDP socket, unless this is a headless run, with the address the clients dial.
fn open_socket(options: &Options) -> Result<(Option<UdpSocketHandle>, SocketAddrV4), String> {
	let local = SocketAddrV4::new(options.bind, options.port);
	if options.ticks.is_some() {
		return Ok((None, local));
	}
	let socket = UdpSocketHandle::bind(local).map_err(|why| format!("bind {local}: {why}"))?;
	let address = match socket.local_addr().map_err(|why| why.to_string())? {
		SocketAddr::V4(address) => address,
		SocketAddr::V6(_) => return Err("not an IPv4 address".to_owned()),
	};
	Ok((Some(socket), address))
}

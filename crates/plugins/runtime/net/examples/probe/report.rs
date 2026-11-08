//! The JSON report of one session (format `pzr-net-session/1`, shared with `tools/parity/net_session/python_side.py`).

use pz_net::{ClientSession, Phase, SessionEvent};
use serde_json::{Value, json};

const FORMAT: &str = "pzr-net-session/1";

/// What the probe collects from the event stream.
pub struct Report {
	user: String,
	phases: Vec<(u64, String)>,
	first_order: Vec<u16>,
	data_sets: std::collections::BTreeMap<String, usize>,
	denied: Option<String>,
	closed: Option<String>,
	summary: Option<Value>,
	started: std::time::Instant,
}

impl Report {
	pub fn new(user: &str) -> Self {
		Self {
			user: user.to_owned(),
			phases: Vec::new(),
			first_order: Vec::new(),
			data_sets: std::collections::BTreeMap::new(),
			denied: None,
			closed: None,
			summary: None,
			started: std::time::Instant::now(),
		}
	}

	pub fn on_event(
		&mut self,
		event: &SessionEvent,
	) {
		let at = self.started.elapsed().as_millis() as u64;
		match event {
			SessionEvent::PhaseChanged(phase) => {
				self.phases.push((at, phase_name(*phase).to_owned()))
			}
			SessionEvent::Packet(packet) if !self.first_order.contains(&packet.type_id) => {
				self.first_order.push(packet.type_id);
			}
			SessionEvent::DataSetComplete {
				set,
				bytes,
			} => {
				self.data_sets.insert(set.to_string(), *bytes);
			}
			SessionEvent::Denied {
				reason,
			} => self.denied = Some(reason.clone()),
			SessionEvent::Closed(reason) => self.closed = Some(format!("{reason:?}")),
			_ => {}
		}
	}

	/// Takes the counters of the session at the end of the run.
	pub fn finish(
		&mut self,
		session: &ClientSession,
	) {
		let counts = session.packet_counts();
		let stats = session.transport_stats();
		let chunks = session.chunk_stats();
		let details = session.details().map(|d| {
			json!({"map": d.map, "max_players": d.max_players, "options": d.options.0.len(), "start": d.start,
				"mods": d.mods.len()})
		});
		self.summary = Some(json!({
			"phase": phase_name(session.phase()),
			"reached_world": session.online_id().is_some(),
			"regions": session.regions(),
			"data_sets": self.data_sets,
			"details": details,
			"spawn": session.spawn(),
			"online_id": session.online_id(),
			"packets": {
				"total": counts.by_type.values().sum::<u64>(),
				"by_type": counts.by_type.iter().map(|(k, v)| (k.to_string(), json!(v))).collect::<serde_json::Map<_, _>>(),
				"first_order": self.first_order,
				"full": counts.full, "partial": counts.partial, "no_codec": counts.no_codec, "failed": counts.failed,
			},
			"chunks": {"requested": session.chunks_requested(), "loaded": session.chunks_loaded(),
				"retried": chunks.retried, "bytes": chunks.bytes},
			"transport": {
				"datagrams_in": stats.datagrams_in, "datagrams_out": stats.datagrams_out,
				"resends": stats.send.resends, "duplicates": stats.receive.duplicate_frames,
				"bad_datagrams": stats.bad_datagrams, "bad_messages": stats.bad_messages,
			},
		}));
	}

	pub fn to_json(&self) -> Value {
		let mut report = self.summary.clone().unwrap_or_else(|| json!({}));
		report["format"] = json!(FORMAT);
		report["client"] = json!("rust");
		report["user"] = json!(self.user);
		report["phases"] = json!(self.phases);
		report["denied"] = json!(self.denied);
		report["closed"] = json!(self.closed);
		report
	}
}

fn phase_name(phase: Phase) -> &'static str {
	match phase {
		Phase::Connecting => "connecting",
		Phase::LoggingIn => "login",
		Phase::FetchingCharacters => "characters",
		Phase::Queued => "queued",
		Phase::Checking => "checking",
		Phase::Downloading => "downloading",
		Phase::CreatingCharacter => "creating",
		Phase::EnteringWorld => "entering",
		Phase::InWorld => "in_world",
		Phase::Denied => "denied",
		Phase::Kicked => "kicked",
		Phase::Closed => "closed",
	}
}

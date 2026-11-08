//! The server's JSON report and event lines, in the formats the net harnesses read (`pzr-net-stub-server/1`): written by the replay stub
//! example and by the server app, so both say the same thing in the same words.

use serde_json::{Value, json};

use crate::types::events::{ServerEvent, ServerEventKind, ServerStats};

/// The `format` field of the report.
pub const REPORT_FORMAT: &str = "pzr-net-stub-server/1";

/// One line of the event log: when it happened, which client, and what.
pub fn event_line(
	at_ms: u64,
	event: &ServerEvent,
) -> Value {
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
		ServerEventKind::LoginAccepted {
			user,
		} => ("login_accepted", json!({"user": user})),
		ServerEventKind::LoginDenied {
			user,
			reason,
		} => ("login_denied", json!({"user": user, "reason": reason})),
		ServerEventKind::PhaseChanged(phase) => ("phase", json!({"phase": format!("{phase:?}")})),
		ServerEventKind::EnteredWorld {
			user,
		} => ("entered_world", json!({"user": user})),
		ServerEventKind::Unanswered {
			type_id,
		} => ("unanswered", json!({"type": type_id})),
		ServerEventKind::DecodeError {
			type_id,
		} => ("decode_error", json!({"type": type_id})),
		ServerEventKind::Unexpected {
			type_id,
			why,
		} => ("unexpected", json!({"type": type_id, "why": why})),
		ServerEventKind::Left(reason) => ("left", json!({"reason": format!("{reason:?}")})),
	}
}

/// The counters of the server so far, with the clients connected now and the time since the server started.
pub fn stats_report(
	stats: &ServerStats,
	clients_now: usize,
	elapsed_ms: u64,
) -> Value {
	json!({
		"format": REPORT_FORMAT,
		"elapsed_ms": elapsed_ms,
		"clients_now": clients_now,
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

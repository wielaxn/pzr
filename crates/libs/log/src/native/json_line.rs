//! The native JSON lines: one object per line, each fact its own field.

use super::NATIVE_FORMAT_VERSION;
use super::escape_json;
use super::event::NativeEvent;
use crate::identity::Identity;
use crate::report_links::ISSUES_LINK;

/// The first line of a native JSON file: the header record.
pub fn json_header(identity: &Identity, started: &str) -> String {
	format!(
		"{{\"kind\":\"header\",\"format\":{NATIVE_FORMAT_VERSION},\"engine\":\"pzr\",\"version\":\"{}\",\"rev\":\"{}\",\"dirty\":{},\
         \"game_build\":\"{}\",\"report\":\"{}\",\"started\":\"{}\"}}",
		escape_json(&identity.engine_version),
		escape_json(&identity.git_revision),
		identity.dirty,
		escape_json(&identity.game_build),
		escape_json(ISSUES_LINK),
		escape_json(started)
	)
}

/// One event as a JSON object. A fact that is unknown is `null`.
pub fn json_line(event: &NativeEvent<'_>) -> String {
	format!(
		"{{\"kind\":\"event\",\"elapsed_ms\":{},\"tick\":{},\"frame\":{},\"level\":\"{}\",\"category\":\"{}\",\"stock_category\":{},\
         \"module\":{},\"file\":{},\"line\":{},\"function\":{},\"type\":{},\"trait\":{},\"message\":\"{}\"}}",
		event.elapsed_ms,
		event.tick,
		event.frame,
		event.level.name(),
		escape_json(event.category),
		optional(event.stock_category.unwrap_or("")),
		optional(event.module_path),
		optional(event.file),
		event.line,
		optional(event.function),
		optional(event.type_name),
		optional(event.trait_name),
		escape_json(event.message)
	)
}

fn optional(text: &str) -> String {
	if text.is_empty() {
		"null".to_owned()
	} else {
		format!("\"{}\"", escape_json(text))
	}
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::level::Level;

	fn event(message: &str) -> NativeEvent<'_> {
		NativeEvent {
			level: Level::Warn,
			category: "net",
			stock_category: Some("Network"),
			module_path: "pz_net",
			file: "a.rs",
			line: 7,
			function: "connect",
			type_name: "",
			trait_name: "",
			message,
			tick: 3,
			frame: 4,
			elapsed_ms: 12,
		}
	}

	#[test]
	fn an_event_line_has_every_field() {
		assert_eq!(
			json_line(&event("a \"b\"")),
			"{\"kind\":\"event\",\"elapsed_ms\":12,\"tick\":3,\"frame\":4,\"level\":\"warn\",\"category\":\"net\",\
             \"stock_category\":\"Network\",\"module\":\"pz_net\",\"file\":\"a.rs\",\"line\":7,\"function\":\"connect\",\
             \"type\":null,\"trait\":null,\"message\":\"a \\\"b\\\"\"}"
		);
	}

	#[test]
	fn the_header_has_the_format_version_and_the_engine() {
		let identity = Identity {
			engine_version: "0.1.0".into(),
			git_revision: "abc".into(),
			dirty: true,
			game_build: "42.22.0 e013dbb529".into(),
			stock_version_line: String::new(),
		};
		let header = json_header(&identity, "2026-11-12 10:00:00");
		assert!(header.starts_with(
			"{\"kind\":\"header\",\"format\":1,\"engine\":\"pzr\",\"version\":\"0.1.0\""
		));
		assert!(header.contains("\"dirty\":true"));
	}
}

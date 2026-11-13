//! The native text line: `[t=<tick> f=<frame>] LEVEL category | source message`.

use super::NATIVE_FORMAT_VERSION;
use super::event::NativeEvent;
use crate::config::SourceDetail;
use crate::identity::Identity;

/// The first lines of a native text file: what produced it and the format version.
pub fn text_header(identity: &Identity, started: &str) -> Vec<String> {
	vec![
		format!("# pzr native log, format {NATIVE_FORMAT_VERSION}, started {started}"),
		format!("# {}", identity.banner_line()),
	]
}

/// One event as a line (the message keeps its own line breaks).
pub fn text_line(event: &NativeEvent<'_>, detail: SourceDetail) -> String {
	let source = match detail {
		SourceDetail::None => String::new(),
		SourceDetail::Short => format!("{} ", short_source(event)),
		SourceDetail::Full => format!("{} ({}:{}) ", full_source(event), event.file, event.line),
	};
	format!(
		"[t={} f={}] {} {} | {}{}",
		event.tick,
		event.frame,
		event.level.padded_word(),
		event.category,
		source,
		event.message
	)
}

/// `Type::function`, or `function`, or empty when nothing is known.
fn short_source(event: &NativeEvent<'_>) -> String {
	match (event.type_name.is_empty(), event.function.is_empty()) {
		(_, true) => String::new(),
		(true, false) => event.function.to_owned(),
		(false, false) => format!("{}::{}", event.type_name, event.function),
	}
}

/// `module::<Type as Trait>::function`, with the parts that are known.
fn full_source(event: &NativeEvent<'_>) -> String {
	let owner = match (event.type_name.is_empty(), event.trait_name.is_empty()) {
		(true, _) => String::new(),
		(false, true) => event.type_name.to_owned(),
		(false, false) => format!("<{} as {}>", event.type_name, event.trait_name),
	};
	[event.module_path, owner.as_str(), event.function]
		.into_iter()
		.filter(|part| !part.is_empty())
		.collect::<Vec<_>>()
		.join("::")
}

#[cfg(test)]
mod tests {
	use super::*;
	use crate::level::Level;

	fn event() -> NativeEvent<'static> {
		NativeEvent {
			level: Level::Debug,
			category: "nav.path",
			stock_category: None,
			module_path: "pz_nav::logic::search",
			file: "crates/plugins/simulation/nav/src/logic/search.rs",
			line: 88,
			function: "search",
			type_name: "Finder",
			trait_name: "",
			message: "visited 12 nodes",
			tick: 18234,
			frame: 18240,
			elapsed_ms: 0,
		}
	}

	#[test]
	fn the_full_line_names_module_type_function_file_and_line() {
		assert_eq!(
			text_line(&event(), SourceDetail::Full),
			"[t=18234 f=18240] DEBUG nav.path | pz_nav::logic::search::Finder::search \
             (crates/plugins/simulation/nav/src/logic/search.rs:88) visited 12 nodes"
		);
	}

	#[test]
	fn a_trait_impl_is_shown_as_type_as_trait() {
		let mut e = event();
		e.trait_name = "WorldView";
		assert!(
			text_line(&e, SourceDetail::Full).contains("search::<Finder as WorldView>::search (")
		);
	}

	#[test]
	fn the_short_and_none_forms() {
		assert_eq!(
			text_line(&event(), SourceDetail::Short),
			"[t=18234 f=18240] DEBUG nav.path | Finder::search visited 12 nodes"
		);
		assert_eq!(
			text_line(&event(), SourceDetail::None),
			"[t=18234 f=18240] DEBUG nav.path | visited 12 nodes"
		);
	}

	#[test]
	fn the_header_carries_the_format_version_and_the_identity() {
		let identity = Identity {
			engine_version: "0.1.0".into(),
			git_revision: "abc".into(),
			dirty: false,
			game_build: "42.22.0 e013dbb529".into(),
			stock_version_line: String::new(),
		};
		let header = text_header(&identity, "2026-11-12 10:00:00");
		assert_eq!(
			header[0],
			"# pzr native log, format 1, started 2026-11-12 10:00:00"
		);
		assert!(header[1].starts_with("# engine=pzr 0.1.0 rev=abc"));
	}
}

//! The text line of the compat set (spec LG11 to LG13).

use crate::clock::LocalStamp;
use crate::stock_level::StockLevel;
use crate::thousands::with_thousands;

/// Width the category is padded to; longer names are not cut.
const CATEGORY_WIDTH: usize = 12;
/// Width the caller is padded to.
const CALLER_WIDTH: usize = 36;

/// The parts of one line.
#[derive(Debug, Clone, Copy)]
pub struct LineParts<'a> {
	/// The level the line is written at; it picks the word.
	pub level: StockLevel,
	/// The stock category's name.
	pub category: &'a str,
	/// The frame number.
	pub frame: u64,
	/// The machine's uptime in milliseconds, shown as `st:` on a server.
	pub server_ms: Option<u64>,
	/// The caller, shown as ` at <caller>` on warn, error and debug lines.
	pub caller: Option<&'a str>,
	/// The message; a final line break is cut, inner ones stay with no prefix on their lines.
	pub text: &'a str,
}

/// The line as the console file and standard output have it: `<word><category> f:<frame>[ st:<ms>][ at <caller>]> <text>`.
pub fn console_line(parts: &LineParts<'_>) -> String {
	let mut line = String::with_capacity(64 + parts.text.len());
	line.push_str(parts.level.word());
	line.push_str(&format!(
		"{:<CATEGORY_WIDTH$} f:{}",
		parts.category, parts.frame
	));
	if let Some(ms) = parts.server_ms {
		line.push_str(" st:");
		line.push_str(&with_thousands(ms));
	}
	if let Some(caller) = parts.caller {
		line.push_str(&format!(" at {caller:<CALLER_WIDTH$}"));
	}
	line.push_str("> ");
	line.push_str(without_final_line_break(parts.text));
	line
}

/// The same line for the DebugLog file: the time stamp in front, one full stop after the last character (spec LG12).
pub fn debug_log_line(stamp: &LocalStamp, console_line: &str) -> String {
	format!("{}{console_line}.", stamp.line_prefix())
}

/// The caller of an engine line: `<owner>.<function>`, the owner being the type when there is one, else the last part of the module.
pub fn caller_text(module_path: &str, type_name: &str, function: &str) -> String {
	let owner = match without_generics(type_name) {
		"" => module_path.rsplit("::").next().unwrap_or(module_path),
		type_name => type_name,
	};
	format!("{owner}.{function}")
}

fn without_generics(name: &str) -> &str {
	name.split('<').next().unwrap_or(name)
}

fn without_final_line_break(text: &str) -> &str {
	let text = text.strip_suffix('\n').unwrap_or(text);
	text.strip_suffix('\r').unwrap_or(text)
}

#[cfg(test)]
mod tests {
	use super::*;

	fn parts<'a>(level: StockLevel, text: &'a str) -> LineParts<'a> {
		LineParts {
			level,
			category: "General",
			frame: 0,
			server_ms: None,
			caller: None,
			text,
		}
	}

	#[test]
	fn a_println_line_has_no_caller() {
		let line = console_line(&parts(StockLevel::General, "Loading Mods"));
		assert_eq!(line, "LOG  : General      f:0> Loading Mods");
	}

	#[test]
	fn a_long_category_is_not_cut() {
		let mut p = parts(StockLevel::General, "x");
		p.category = "NetworkFileDebug";
		assert_eq!(console_line(&p), "LOG  : NetworkFileDebug f:0> x");
	}

	#[test]
	fn a_server_line_has_the_machine_clock_with_thousands() {
		let mut p = parts(StockLevel::General, "Initialising Server Systems...");
		p.category = "Network";
		p.server_ms = Some(332_132_750);
		assert_eq!(
			console_line(&p),
			"LOG  : Network      f:0 st:332,132,750> Initialising Server Systems..."
		);
	}

	#[test]
	fn a_warning_has_its_caller_padded_to_36() {
		let mut p = parts(StockLevel::Warning, "color not found");
		p.category = "Lua";
		p.caller = Some("Lua(Vanilla).namedColorToTable");
		assert_eq!(
			console_line(&p),
			"WARN : Lua          f:0 at Lua(Vanilla).namedColorToTable      > color not found"
		);
	}

	#[test]
	fn an_empty_text_leaves_nothing_after_the_marker() {
		assert_eq!(
			console_line(&parts(StockLevel::General, "")),
			"LOG  : General      f:0> "
		);
	}

	#[test]
	fn a_multi_line_text_keeps_its_inner_breaks_raw_and_loses_the_last() {
		assert_eq!(
			console_line(&parts(StockLevel::General, "a\nb\n")),
			"LOG  : General      f:0> a\nb"
		);
	}

	#[test]
	fn the_debug_log_line_has_a_stamp_and_a_full_stop() {
		let stamp = LocalStamp {
			year: 2026,
			month: 11,
			day: 11,
			hour: 23,
			minute: 0,
			second: 59,
			millisecond: 109,
		};
		let line = debug_log_line(&stamp, "LOG  : General      f:0> RAM: 8 Mb");
		assert_eq!(
			line,
			"[11-11-26 23:00:59.109] LOG  : General      f:0> RAM: 8 Mb."
		);
	}

	#[test]
	fn the_caller_is_the_type_or_the_module() {
		assert_eq!(
			caller_text("pz_nav::search", "Finder<_>", "step"),
			"Finder.step"
		);
		assert_eq!(caller_text("pz_nav::search", "", "find"), "search.find");
	}
}

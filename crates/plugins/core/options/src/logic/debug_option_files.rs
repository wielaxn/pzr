//! The two files of the debug registry (spec/ui/debug-mode.md DB33, DB34): `debug-options.ini` in the cache folder and the list `messaging/DebugOptions_list.xml`,
//! in the byte shapes the stock writes.

use crate::types::debug_option::DebugOption;

/// The first line of the ini file.
const VERSION_LINE: &str = "Version=1";

fn bool_text(value: bool) -> &'static str {
	if value {
		"true"
	} else {
		"false"
	}
}

/// The ini text: the version line, then for each option, in order, a comment line with the default and the line `name=value`, the entries
/// separated by an empty line and the last one with no line break after it.
pub fn ini_text(options: &[DebugOption]) -> String {
	let entries: Vec<String> = options
		.iter()
		.map(|option| {
			format!("# {}\n{}={}", bool_text(option.default), option.name, bool_text(option.value))
		})
		.collect();
	format!("{VERSION_LINE}\n{}", entries.join("\n\n"))
}

/// The pairs `name=value` of an ini text; comment lines, empty lines and the version line are not options.
pub fn parse_ini(text: &str) -> Vec<(String, bool)> {
	text.lines()
		.filter(|line| !line.starts_with('#') && !line.starts_with("Version="))
		.filter_map(|line| line.split_once('='))
		.map(|(name, value)| (name.to_owned(), value.trim() == "true"))
		.collect()
}

/// The list file: every option and its value as an `options` element under `debugOptionsXml`, indented by four spaces.
pub fn list_xml(options: &[(String, bool)]) -> String {
	let mut text = String::from("<debugOptionsXml>\n");
	for (name, value) in options {
		text.push_str(&format!(
			"    <options>\n        <name>{name}</name>\n        <value>{}</value>\n    </options>\n",
			bool_text(*value)
		));
	}
	text.push_str("</debugOptionsXml>\n");
	text
}

/// The pairs of a list or trigger file: each `options` element's `name` and `value`.
pub fn parse_list_xml(text: &str) -> Vec<(String, bool)> {
	let element = |text: &str, tag: &str| -> Option<String> {
		let open = format!("<{tag}>");
		let close = format!("</{tag}>");
		let start = text.find(&open)? + open.len();
		let end = text[start..].find(&close)? + start;
		Some(text[start..end].trim().to_owned())
	};
	text.split("<options>")
		.skip(1)
		.filter_map(|part| Some((element(part, "name")?, element(part, "value")? == "true")))
		.collect()
}

#[cfg(test)]
mod tests {
	use super::*;

	fn option(
		name: &str,
		default: bool,
		value: bool,
	) -> DebugOption {
		DebugOption {
			name: name.to_owned(),
			default,
			debug_only: false,
			value,
		}
	}

	#[test]
	fn the_ini_text_has_a_version_line_and_entries_with_the_default_as_a_comment() {
		let options = [option("A.B", false, true), option("C", true, true)];
		assert_eq!(ini_text(&options), "Version=1\n# false\nA.B=true\n\n# true\nC=true");
	}

	#[test]
	fn an_ini_text_reads_back_to_its_pairs() {
		let options = [option("A.B", false, true), option("C", true, false)];
		assert_eq!(
			parse_ini(&ini_text(&options)),
			[("A.B".to_owned(), true), ("C".to_owned(), false)]
		);
	}

	#[test]
	fn the_list_file_and_its_reader_agree() {
		let pairs = vec![("A.B".to_owned(), true), ("C".to_owned(), false)];
		let text = list_xml(&pairs);
		assert!(text.starts_with(
			"<debugOptionsXml>\n    <options>\n        <name>A.B</name>\n        <value>true</value>\n"
		));
		assert_eq!(parse_list_xml(&text), pairs);
	}
}

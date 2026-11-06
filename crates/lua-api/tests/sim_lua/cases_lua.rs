//! A case file as the Lua table the runner loads: `tools/oracle/sim.py` writes the cases the same way
//! (`lua_literal`): objects become tables with string keys, arrays sequences, null a table `{null=true}`.

use serde_json::Value as Json;

/// The Lua source of a chunk that returns the list of cases.
pub fn cases_source(lines: &[String]) -> String {
	let cases: Vec<String> = lines
		.iter()
		.map(|line| literal(&serde_json::from_str(line).expect("case files parse")))
		.collect();
	format!("return {{{}}}\n", cases.join(",\n"))
}

fn literal(value: &Json) -> String {
	match value {
		Json::Null => "{null=true}".to_owned(),
		Json::Bool(flag) => flag.to_string(),
		Json::Number(number) => number_literal(number),
		Json::String(text) => string_literal(text),
		Json::Array(items) => {
			let items: Vec<String> = items.iter().map(literal).collect();
			format!("{{{}}}", items.join(","))
		}
		Json::Object(map) => {
			let pairs: Vec<String> = map
				.iter()
				.map(|(key, value)| format!("[{}]={}", string_literal(key), literal(value)))
				.collect();
			format!("{{{}}}", pairs.join(","))
		}
	}
}

/// A number as Lua source, with every digit of a decimal kept.
fn number_literal(number: &serde_json::Number) -> String {
	if let Some(whole) = number.as_i64() {
		return whole.to_string();
	}
	format!("{:?}", number.as_f64().unwrap_or(f64::NAN))
}

/// A string as Lua source: every byte outside printable ASCII is a decimal escape.
fn string_literal(text: &str) -> String {
	let mut out = String::from("\"");
	for byte in text.bytes() {
		match byte {
			b'"' | b'\\' => {
				out.push('\\');
				out.push(byte as char);
			}
			0x20..=0x7e => out.push(byte as char),
			other => out.push_str(&format!("\\{other:03}")),
		}
	}
	out.push('"');
	out
}

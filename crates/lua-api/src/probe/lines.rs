//! The JSON lines the probes and the boot report write, one struct per `kind`. `serde_json` writes the fields in the
//! order declared here, which is the order the harness files (`tools/parity/lua_api_surface/README.md`,
//! `tools/parity/lua_boot_globals/README.md`) list them in.

use serde::Serialize;

/// `text` of one line: compact JSON on one line.
pub(crate) fn line(value: &impl Serialize) -> String {
	serde_json::to_string(value).expect("a probe line is plain JSON")
}

#[derive(Serialize)]
pub(crate) struct ClassLine<'a> {
	pub kind: &'static str,
	pub class: &'a str,
	pub index_type: &'a str,
	pub meta_keys: &'a [String],
	pub methods: &'a [String],
}

#[derive(Serialize)]
pub(crate) struct ClassTableLine<'a> {
	pub kind: &'static str,
	pub path: &'a str,
	pub class: &'a str,
	pub members: &'a [String],
}

#[derive(Serialize)]
pub(crate) struct GlobalFunctionLine<'a> {
	pub kind: &'static str,
	pub name: &'a str,
	pub origin: &'a str,
}

#[derive(Serialize)]
pub(crate) struct EventLine<'a> {
	pub kind: &'static str,
	pub name: &'a str,
}

#[derive(Serialize)]
pub(crate) struct GlobalLine<'a> {
	pub kind: &'static str,
	pub name: &'a str,
	#[serde(rename = "type")]
	pub type_word: &'a str,
	pub size: &'a str,
	pub class: &'a str,
}

#[derive(Serialize)]
pub(crate) struct CallbackLine<'a> {
	pub kind: &'static str,
	pub name: &'a str,
	#[serde(rename = "type")]
	pub type_word: &'a str,
}

#[derive(Serialize)]
pub(crate) struct FileLine<'a> {
	pub kind: &'static str,
	pub path: &'a str,
	pub status: &'a str,
	pub via_require: bool,
	pub message: &'a str,
	pub missing: &'a str,
	pub placeholders: &'a [String],
}

#[derive(Serialize)]
pub(crate) struct MissingModuleLine<'a> {
	pub kind: &'static str,
	pub requirer: &'a str,
	pub module: &'a str,
}

#[derive(Serialize)]
pub(crate) struct PlaceholderLine<'a> {
	pub kind: &'static str,
	pub name: &'a str,
	pub calls: usize,
	pub first_file: &'a str,
}

#[derive(Serialize)]
pub(crate) struct SummaryLine {
	pub kind: &'static str,
	pub files: usize,
	pub loaded: usize,
	pub failed: usize,
	pub missing_modules: usize,
	pub lua_defined_functions: usize,
	pub placeholders_called: usize,
}

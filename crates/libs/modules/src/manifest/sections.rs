//! The small tables of the manifest: `[dependencies]`, `[order]`, `[load]`, `[content]`, `[replaces]`, `[overrides]` and `[options]`.

use std::collections::BTreeMap;

use semver::VersionReq;

use super::fields::Fields;
use super::references::{is_namespace, module_reference, node_name};
use super::{
	Content, Dependency, LoadWhen, Mount, OptionDef, OptionKind, OptionValue, OrderEdges, Part,
	Replaces, VANILLA,
};
use crate::refusal::{Refusal, RefusalKind, Warning};

/// The key of `[dependencies]` that lists modules used when present.
const OPTIONAL_KEY: &str = "optional";

fn bad_value(message: String) -> Refusal {
	Refusal::new(RefusalKind::BadValue, message)
}

/// `[dependencies]`: the required ones, and the `optional = [...]` list.
pub(super) fn read_dependencies(
	table: &toml::Table,
	own_namespace: &str,
	warnings: &mut Vec<Warning>,
) -> Result<(Vec<Dependency>, Vec<String>), Refusal> {
	let mut required = Vec::new();
	let mut optional = Vec::new();
	for (namespace, value) in table {
		if namespace == OPTIONAL_KEY && value.is_array() {
			optional = optional_names(value)?;
			continue;
		}
		let namespace = module_reference(namespace, "dependencies")?;
		if namespace == own_namespace {
			return Err(bad_value("a module cannot depend on itself".to_owned()));
		}
		required.push(read_dependency(&namespace, value, warnings)?);
	}
	Ok((required, optional))
}

fn optional_names(value: &toml::Value) -> Result<Vec<String>, Refusal> {
	let items = value.as_array().into_iter().flatten();
	items
		.map(|item| {
			let text = item.as_str().ok_or_else(|| {
				Refusal::new(
					RefusalKind::WrongType,
					"`dependencies.optional` must be a list of text",
				)
			})?;
			module_reference(text, "dependencies.optional")
		})
		.collect()
}

fn read_dependency(
	namespace: &str,
	value: &toml::Value,
	warnings: &mut Vec<Warning>,
) -> Result<Dependency, Refusal> {
	match value {
		toml::Value::String(requirement) => Ok(Dependency {
			namespace: namespace.to_owned(),
			requirement: parse_requirement(namespace, requirement)?,
			mount: Mount::Game,
		}),
		toml::Value::Table(table) => read_dependency_table(namespace, table, warnings),
		_ => Err(Refusal::new(
			RefusalKind::WrongType,
			format!("the dependency on `{namespace}` must be a version requirement or a table"),
		)),
	}
}

fn read_dependency_table(
	namespace: &str,
	table: &toml::Table,
	warnings: &mut Vec<Warning>,
) -> Result<Dependency, Refusal> {
	let path = format!("dependencies.{namespace}");
	let mut fields = Fields::new(&path, table);
	let requirement = fields.text("version")?.unwrap_or("*");
	let mount = fields.text("mount")?;
	fields.finish(warnings);
	if mount.is_some() && namespace != VANILLA {
		return Err(bad_value(format!(
			"`mount` is for `vanilla` only, not `{namespace}`"
		)));
	}
	let mount = match mount {
		None | Some("game") => Mount::Game,
		Some("data") => Mount::Data,
		Some(other) => {
			return Err(bad_value(format!(
				"`mount` must be `game` or `data`, not `{other}`"
			)));
		}
	};
	Ok(Dependency {
		namespace: namespace.to_owned(),
		requirement: parse_requirement(namespace, requirement)?,
		mount,
	})
}

fn parse_requirement(namespace: &str, text: &str) -> Result<VersionReq, Refusal> {
	VersionReq::parse(text).map_err(|why| {
		bad_value(format!(
			"the requirement `{text}` on `{namespace}` is not a version requirement: {why}"
		))
	})
}

/// `[order]`.
pub(super) fn read_order(
	table: &toml::Table,
	warnings: &mut Vec<Warning>,
) -> Result<OrderEdges, Refusal> {
	let mut fields = Fields::new("order", table);
	let before = names(&mut fields, "before")?;
	let after = names(&mut fields, "after")?;
	fields.finish(warnings);
	Ok(OrderEdges { before, after })
}

fn names(fields: &mut Fields<'_>, key: &'static str) -> Result<Vec<super::NodeName>, Refusal> {
	let section = fields.key_path(key);
	fields
		.text_list(key)?
		.unwrap_or_default()
		.into_iter()
		.map(|text| node_name(text, &section))
		.collect()
}

/// `[load] when`.
pub(super) fn read_load(
	table: &toml::Table,
	warnings: &mut Vec<Warning>,
) -> Result<Option<LoadWhen>, Refusal> {
	let mut fields = Fields::new("load", table);
	let when = fields.text("when")?;
	fields.finish(warnings);
	when.map(parse_when).transpose()
}

fn parse_when(text: &str) -> Result<LoadWhen, Refusal> {
	match text {
		"always" => Ok(LoadWhen::Always),
		"debug" => Ok(LoadWhen::Debug),
		"demand" => Ok(LoadWhen::Demand),
		"fallback" => Ok(LoadWhen::Fallback),
		other => Err(bad_value(format!(
			"`load.when` must be always, debug, demand or fallback, not `{other}`"
		))),
	}
}

/// `[content]`.
pub(super) fn read_content(
	table: &toml::Table,
	warnings: &mut Vec<Warning>,
) -> Result<Content, Refusal> {
	let mut fields = Fields::new("content", table);
	let media = fields.text("media")?;
	let assets = fields.text("assets")?;
	fields.finish(warnings);
	for (key, folder) in [("media", media), ("assets", assets)] {
		if let Some(folder) = folder {
			check_module_folder(&format!("content.{key}"), folder)?;
		}
	}
	Ok(Content {
		media: media.map(str::to_owned),
		assets: assets.map(str::to_owned),
	})
}

/// A path inside the module folder: relative, with no `..`.
pub(super) fn check_module_folder(key: &str, path: &str) -> Result<(), Refusal> {
	let absolute = path.starts_with('/') || path.starts_with('\\') || path.contains(':');
	let escapes = path.split(['/', '\\']).any(|part| part == "..");
	if path.is_empty() || absolute || escapes {
		return Err(bad_value(format!(
			"`{key}` must be a folder inside the module, not `{path}`"
		)));
	}
	Ok(())
}

/// `[replaces]`.
pub(super) fn read_replaces(
	table: &toml::Table,
	warnings: &mut Vec<Warning>,
) -> Result<Replaces, Refusal> {
	let mut fields = Fields::new("replaces", table);
	let parts = fields.text_list("parts")?.unwrap_or_default();
	let required = fields.boolean("required")?.unwrap_or(false);
	fields.finish(warnings);
	let parts = parts
		.into_iter()
		.map(parse_part)
		.collect::<Result<Vec<_>, _>>()?;
	Ok(Replaces { parts, required })
}

/// The id of a first-party Rust plugin starts with this; replacing one needs the wasm runtime (spec PM8.1).
const PLUGIN_PART_PREFIX: &str = "plugin.";

fn parse_part(id: &str) -> Result<Part, Refusal> {
	match id {
		"menu.main" => Ok(Part::MenuMain),
		"menu.fallback" => Ok(Part::MenuFallback),
		"ui.theme" => Ok(Part::UiTheme),
		"debug.launcher" => Ok(Part::DebugLauncher),
		_ if id.starts_with(PLUGIN_PART_PREFIX) => {
			Err(Refusal::new(RefusalKind::WasmEntry, WASM_REFUSAL))
		}
		_ => Err(bad_value(format!(
			"`{id}` is not an engine part a module may replace"
		))),
	}
}

/// The message of a refused wasm entry (spec PM2.2).
pub const WASM_REFUSAL: &str = "wasm entry points are not supported by this engine build";

/// `[overrides]`: `"<namespace>" = ["exact/relative/path", ...]`.
pub(super) fn read_overrides(
	table: &toml::Table,
) -> Result<BTreeMap<String, Vec<String>>, Refusal> {
	let mut overrides = BTreeMap::new();
	for (namespace, value) in table {
		let namespace = module_reference(namespace, "overrides")?;
		let paths = value
			.as_array()
			.into_iter()
			.flatten()
			.map(|path| path.as_str().map(str::to_owned))
			.collect::<Option<Vec<_>>>()
			.ok_or_else(|| {
				Refusal::new(
					RefusalKind::WrongType,
					format!("`overrides.{namespace}` must be a list of paths"),
				)
			})?;
		for path in &paths {
			check_module_folder(&format!("overrides.{namespace}"), path)?;
		}
		overrides.insert(namespace, paths);
	}
	Ok(overrides)
}

/// `[options]`: `name = { kind = "bool"|"number"|"text"|"choice", default = ..., label = "..." }`.
pub(super) fn read_options(
	table: &toml::Table,
	warnings: &mut Vec<Warning>,
) -> Result<Vec<OptionDef>, Refusal> {
	table
		.iter()
		.map(|(name, value)| read_option(name, value, warnings))
		.collect()
}

fn read_option(
	name: &str,
	value: &toml::Value,
	warnings: &mut Vec<Warning>,
) -> Result<OptionDef, Refusal> {
	let table = value.as_table().ok_or_else(|| {
		Refusal::new(
			RefusalKind::WrongType,
			format!("the option `{name}` must be a table"),
		)
	})?;
	if !is_namespace(name) {
		return Err(bad_value(format!(
			"the option name `{name}` must be like a namespace: a-z, 0-9 and _"
		)));
	}
	let path = format!("options.{name}");
	let mut fields = Fields::new(&path, table);
	let kind = parse_option_kind(fields.require_text("kind")?)?;
	let label = fields.text("label")?.map(str::to_owned);
	let choices: Vec<String> = fields
		.text_list("choices")?
		.unwrap_or_default()
		.into_iter()
		.map(str::to_owned)
		.collect();
	let default = fields.value("default");
	fields.finish(warnings);
	let default = option_default(name, kind, default, &choices)?;
	Ok(OptionDef {
		name: name.to_owned(),
		kind,
		default,
		label,
		choices,
	})
}

fn parse_option_kind(text: &str) -> Result<OptionKind, Refusal> {
	match text {
		"bool" => Ok(OptionKind::Bool),
		"number" => Ok(OptionKind::Number),
		"text" => Ok(OptionKind::Text),
		"choice" => Ok(OptionKind::Choice),
		other => Err(bad_value(format!(
			"an option `kind` must be bool, number, text or choice, not `{other}`"
		))),
	}
}

fn option_default(
	name: &str,
	kind: OptionKind,
	default: Option<&toml::Value>,
	choices: &[String],
) -> Result<OptionValue, Refusal> {
	let wrong = || {
		Refusal::new(
			RefusalKind::WrongType,
			format!("the `default` of option `{name}` does not fit its kind"),
		)
	};
	let default = default.ok_or_else(|| {
		Refusal::new(
			RefusalKind::MissingKey,
			format!("the option `{name}` has no `default`"),
		)
	})?;
	match (kind, default) {
		(OptionKind::Bool, toml::Value::Boolean(flag)) => Ok(OptionValue::Bool(*flag)),
		(OptionKind::Number, toml::Value::Integer(number)) => {
			Ok(OptionValue::Number(*number as f64))
		}
		(OptionKind::Number, toml::Value::Float(number)) => Ok(OptionValue::Number(*number)),
		(OptionKind::Text, toml::Value::String(text)) => Ok(OptionValue::Text(text.clone())),
		(OptionKind::Choice, toml::Value::String(text)) => {
			if choices.contains(text) {
				Ok(OptionValue::Text(text.clone()))
			} else {
				Err(bad_value(format!(
					"the `default` of option `{name}` is not one of its `choices`"
				)))
			}
		}
		_ => Err(wrong()),
	}
}

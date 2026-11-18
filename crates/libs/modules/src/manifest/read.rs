//! Reads `module.toml` (spec/mods/pzr-layout.md PM2.1 to PM2.9): types, ranges and names are checked here; what needs the module's files is
//! checked by the validator.

use semver::Version;

use super::fields::Fields;
use super::lua_section::read_lua_section;
use super::references::{RESERVED_NAMESPACES, is_namespace, module_reference};
use super::sections::{
	WASM_REFUSAL, read_content, read_dependencies, read_load, read_options, read_order,
	read_overrides, read_replaces,
};
use super::{
	CURRENT_API_LEVEL, Kind, LOWEST_API_LEVEL, LoadWhen, LuaSection, MAX_NAME_CHARS, Manifest,
	Part, VANILLA,
};
use crate::refusal::{Refusal, RefusalKind, Warning};

/// A manifest that was accepted, with the warnings its text earned.
#[derive(Clone, Debug, PartialEq)]
pub struct Parsed {
	pub manifest: Manifest,
	pub warnings: Vec<Warning>,
}

/// Reads the text of a `module.toml` found in the folder `folder_name` of `modules/`. The namespace must equal the folder name.
// pzr:ext D1380 a module is a folder with a module.toml read by our own manifest rules; the stock has no module layer
pub fn parse_manifest(text: &str, folder_name: &str) -> Result<Parsed, Refusal> {
	let table: toml::Table = text.parse().map_err(|why: toml::de::Error| {
		Refusal::new(RefusalKind::Syntax, format!("module.toml: {why}"))
	})?;
	let mut warnings = Vec::new();
	let manifest = read_manifest(&table, folder_name, &mut warnings)?;
	Ok(Parsed { manifest, warnings })
}

fn read_manifest(
	table: &toml::Table,
	folder_name: &str,
	warnings: &mut Vec<Warning>,
) -> Result<Manifest, Refusal> {
	let mut fields = Fields::new("", table);
	let namespace = read_namespace(&mut fields, folder_name)?;
	let name = read_name(&mut fields)?;
	let version = read_version(&mut fields, &namespace)?;
	let api = read_api(&mut fields)?;
	let description = fields.text("description")?.map(str::to_owned);
	let authors = fields.text("authors")?.map(str::to_owned);
	let url = fields.text("url")?.map(str::to_owned);
	let licence = fields.text("licence")?.map(str::to_owned);
	let kind = read_kind(&mut fields, &namespace)?;
	let requires_debug = fields.boolean("requires_debug")?.unwrap_or(false);
	read_structure_and_patch(&mut fields)?;

	let (dependencies, optional_dependencies) = match fields.table("dependencies")? {
		Some(table) => read_dependencies(table, &namespace, warnings)?,
		None => (Vec::new(), Vec::new()),
	};
	let conflicts = read_module_list(&mut fields, "conflicts")?.unwrap_or_default();
	let only_with = read_module_list(&mut fields, "only_with")?;
	if only_with.is_some() {
		warnings.push(Warning::OnlyWith);
	}
	let order = match fields.table("order")? {
		Some(table) => read_order(table, warnings)?,
		None => Default::default(),
	};
	let load_when = read_load_when(&mut fields, requires_debug, warnings)?;
	let content = match fields.table("content")? {
		Some(table) => read_content(table, warnings)?,
		None => Default::default(),
	};
	let lua = match fields.table("lua")? {
		Some(table) => read_lua_section(table, warnings)?,
		None => LuaSection::default(),
	};
	let replaces = match fields.table("replaces")? {
		Some(table) => Some(read_replaces(table, warnings)?),
		None => None,
	};
	let overrides = match fields.table("overrides")? {
		Some(table) => read_overrides(table)?,
		None => Default::default(),
	};
	let options = match fields.table("options")? {
		Some(table) => read_options(table, warnings)?,
		None => Vec::new(),
	};
	let shim = read_shim(&mut fields, kind)?;
	refuse_wasm(&mut fields)?;
	fields.finish(warnings);
	check_entry_parts(&lua, replaces.as_ref().map(|r| r.parts.as_slice()))?;
	check_no_self_conflict(&namespace, &conflicts)?;
	Ok(Manifest {
		namespace,
		name,
		version,
		api,
		description,
		authors,
		url,
		licence,
		dependencies,
		optional_dependencies,
		conflicts,
		only_with,
		order,
		load_when,
		content,
		lua,
		replaces,
		overrides,
		options,
		kind,
		shim,
	})
}

fn read_namespace(fields: &mut Fields<'_>, folder_name: &str) -> Result<String, Refusal> {
	let namespace = fields.require_text("namespace")?;
	if namespace != VANILLA && RESERVED_NAMESPACES.contains(&namespace) {
		return Err(Refusal::new(
			RefusalKind::ReservedNamespace,
			format!("the namespace `{namespace}` is reserved"),
		));
	}
	if namespace != VANILLA && !is_namespace(namespace) {
		return Err(Refusal::new(
			RefusalKind::BadNamespace,
			format!(
				"the namespace `{namespace}` must be a-z, 0-9 and _, start with a letter and have 2 to 32 characters"
			),
		));
	}
	if namespace != folder_name {
		return Err(Refusal::new(
			RefusalKind::FolderMismatch,
			format!("the namespace `{namespace}` differs from the folder name `{folder_name}`"),
		));
	}
	Ok(namespace.to_owned())
}

fn read_name(fields: &mut Fields<'_>) -> Result<String, Refusal> {
	let name = fields.require_text("name")?;
	if name.chars().count() > MAX_NAME_CHARS {
		return Err(Refusal::new(
			RefusalKind::BadValue,
			format!("`name` is longer than {MAX_NAME_CHARS} characters"),
		));
	}
	Ok(name.to_owned())
}

/// The version is `major.minor.patch`; the vanilla shim writes the plain `1` of its own, which is allowed for it alone.
fn read_version(fields: &mut Fields<'_>, namespace: &str) -> Result<Version, Refusal> {
	let text = fields.require_text("version")?;
	let parsed = Version::parse(text).ok().or_else(|| {
		let plain = !text.is_empty() && text.chars().all(|c| c.is_ascii_digit());
		(plain && namespace == VANILLA)
			.then(|| Version::parse(&format!("{text}.0.0")).ok())
			.flatten()
	});
	parsed.ok_or_else(|| {
		Refusal::new(
			RefusalKind::BadValue,
			format!("`version` `{text}` is not major.minor.patch"),
		)
	})
}

fn read_api(fields: &mut Fields<'_>) -> Result<u32, Refusal> {
	let Some(api) = fields.integer("api")? else {
		return Err(Refusal::new(
			RefusalKind::MissingKey,
			"the manifest has no `api`",
		));
	};
	let level = u32::try_from(api)
		.ok()
		.filter(|level| *level >= 1)
		.ok_or_else(|| {
			Refusal::new(RefusalKind::BadValue, "`api` must be a whole number from 1")
		})?;
	if level > CURRENT_API_LEVEL {
		return Err(Refusal::new(
			RefusalKind::ApiTooNew,
			format!(
				"needs a newer engine: written for module API {level}, this engine has {CURRENT_API_LEVEL}"
			),
		));
	}
	if level < LOWEST_API_LEVEL {
		return Err(Refusal::new(
			RefusalKind::ApiTooOld,
			format!(
				"written for an older engine: module API {level}, the lowest accepted is {LOWEST_API_LEVEL}"
			),
		));
	}
	Ok(level)
}

fn read_kind(fields: &mut Fields<'_>, namespace: &str) -> Result<Option<Kind>, Refusal> {
	let kind = match fields.text("kind")? {
		None => None,
		Some("vanilla-shim") => Some(Kind::VanillaShim),
		Some(other) => {
			return Err(Refusal::new(
				RefusalKind::BadValue,
				format!("`kind` must be `vanilla-shim`, not `{other}`"),
			));
		}
	};
	if (kind == Some(Kind::VanillaShim)) != (namespace == VANILLA) {
		return Err(Refusal::new(
			RefusalKind::ReservedNamespace,
			"`vanilla` is the namespace of the shim, and only the shim has `kind = \"vanilla-shim\"`",
		));
	}
	Ok(kind)
}

/// `structure` and `patch` are the engine numbers the wasm code was built against; they are validated now and mean something once a wasm entry
/// can load.
fn read_structure_and_patch(fields: &mut Fields<'_>) -> Result<(), Refusal> {
	for key in ["structure", "patch"] {
		if let Some(number) = fields.integer(key)?
			&& u32::try_from(number).is_err()
		{
			return Err(Refusal::new(
				RefusalKind::BadValue,
				format!("`{key}` must be a whole number from 0"),
			));
		}
	}
	Ok(())
}

fn read_module_list(
	fields: &mut Fields<'_>,
	key: &'static str,
) -> Result<Option<Vec<String>>, Refusal> {
	let Some(names) = fields.text_list(key)? else {
		return Ok(None);
	};
	names
		.into_iter()
		.map(|name| module_reference(name, key))
		.collect::<Result<Vec<_>, _>>()
		.map(Some)
}

fn read_load_when(
	fields: &mut Fields<'_>,
	requires_debug: bool,
	warnings: &mut Vec<Warning>,
) -> Result<LoadWhen, Refusal> {
	let when = match fields.table("load")? {
		Some(table) => read_load(table, warnings)?,
		None => None,
	};
	match (when, requires_debug) {
		(None, false) => Ok(LoadWhen::Always),
		(None, true) | (Some(LoadWhen::Debug), true) => Ok(LoadWhen::Debug),
		(Some(when), false) => Ok(when),
		(Some(_), true) => Err(Refusal::new(
			RefusalKind::BadValue,
			"`requires_debug = true` is the same as `load.when = \"debug\"`; the manifest says both and they differ",
		)),
	}
}

fn read_shim(fields: &mut Fields<'_>, kind: Option<Kind>) -> Result<Option<toml::Table>, Refusal> {
	let shim = fields.table("shim")?;
	if shim.is_some() && kind != Some(Kind::VanillaShim) {
		return Err(Refusal::new(
			RefusalKind::BadValue,
			"`[shim]` belongs to the vanilla shim only",
		));
	}
	Ok(shim.cloned())
}

/// A `[wasm]` entry is read and then refused: there is no wasm runtime in this build (spec PM2.2).
fn refuse_wasm(fields: &mut Fields<'_>) -> Result<(), Refusal> {
	if fields.table("wasm")?.is_some() {
		return Err(Refusal::new(RefusalKind::WasmEntry, WASM_REFUSAL));
	}
	Ok(())
}

/// `[lua] menu` and `launcher` are allowed only for a module that replaces such a part (spec PM2.7, PM8.2).
fn check_entry_parts(lua: &LuaSection, parts: Option<&[Part]>) -> Result<(), Refusal> {
	let parts = parts.unwrap_or_default();
	let replaces_menu = parts
		.iter()
		.any(|p| matches!(p, Part::MenuMain | Part::MenuFallback));
	let replaces_launcher = parts.contains(&Part::DebugLauncher);
	if lua.menu.is_some() && !replaces_menu {
		return Err(Refusal::new(
			RefusalKind::BadValue,
			"`lua.menu` is only for a module that replaces `menu.main` or `menu.fallback`",
		));
	}
	if lua.launcher.is_some() && !replaces_launcher {
		return Err(Refusal::new(
			RefusalKind::BadValue,
			"`lua.launcher` is only for a module that replaces `debug.launcher`",
		));
	}
	Ok(())
}

fn check_no_self_conflict(namespace: &str, conflicts: &[String]) -> Result<(), Refusal> {
	if conflicts.iter().any(|n| n == namespace) {
		return Err(Refusal::new(
			RefusalKind::BadValue,
			"a module cannot conflict with itself",
		));
	}
	Ok(())
}

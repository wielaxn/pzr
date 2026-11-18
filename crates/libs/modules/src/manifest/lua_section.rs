//! The `[lua]` table (spec/mods/pzr-layout.md PM2.7): the exceptions to the Lua found by folder.

use super::fields::Fields;
use super::sections::check_module_folder;
use super::{DEFAULT_LUA_ROOT, IncludeGlobs, LuaLoad, LuaSection, OrderEntry};
use crate::glob::Glob;
use crate::refusal::{Refusal, RefusalKind, Warning};
use crate::role::Role;

/// The marker in `order` that stands for all the other files.
pub const ORDER_MARKER: &str = "...";

pub(super) fn read_lua_section(
	table: &toml::Table,
	warnings: &mut Vec<Warning>,
) -> Result<LuaSection, Refusal> {
	let mut fields = Fields::new("lua", table);
	let roots = read_roots(&mut fields)?;
	let include = read_include(&mut fields, warnings)?;
	let exclude = read_globs(&mut fields, "exclude")?;
	let order = read_order(&mut fields, warnings)?;
	let load = read_load(&mut fields)?;
	let demand = read_globs(&mut fields, "demand")?;
	let menu = read_entry_file(&mut fields, "menu")?;
	let launcher = read_entry_file(&mut fields, "launcher")?;
	fields.finish(warnings);
	Ok(LuaSection {
		roots_listed: roots.is_some(),
		roots: roots.unwrap_or_else(|| vec![DEFAULT_LUA_ROOT.to_owned()]),
		include,
		exclude,
		order,
		load,
		demand,
		menu,
		launcher,
	})
}

fn read_roots(fields: &mut Fields<'_>) -> Result<Option<Vec<String>>, Refusal> {
	let Some(roots) = fields.text_list("roots")? else {
		return Ok(None);
	};
	for root in &roots {
		check_module_folder("lua.roots", root)?;
	}
	Ok(Some(roots.into_iter().map(str::to_owned).collect()))
}

fn bad_glob(section: &str, pattern: &str, why: crate::glob::GlobError) -> Refusal {
	Refusal::new(
		RefusalKind::BadGlob,
		format!("`{section}` entry `{pattern}`: {why}"),
	)
}

fn parse_globs(section: &str, patterns: &[&str]) -> Result<Vec<Glob>, Refusal> {
	patterns
		.iter()
		.map(|pattern| Glob::parse(pattern).map_err(|why| bad_glob(section, pattern, why)))
		.collect()
}

fn read_globs(fields: &mut Fields<'_>, key: &'static str) -> Result<Vec<Glob>, Refusal> {
	let section = fields.key_path(key);
	let patterns = fields.text_list(key)?.unwrap_or_default();
	parse_globs(&section, &patterns)
}

fn read_include(
	fields: &mut Fields<'_>,
	warnings: &mut Vec<Warning>,
) -> Result<IncludeGlobs, Refusal> {
	let Some(table) = fields.table("include")? else {
		return Ok(IncludeGlobs::default());
	};
	let mut include_fields = Fields::new("lua.include", table);
	let shared = role_globs(&mut include_fields, Role::Shared)?;
	let client = role_globs(&mut include_fields, Role::Client)?;
	let server = role_globs(&mut include_fields, Role::Server)?;
	include_fields.finish(warnings);
	Ok(IncludeGlobs {
		shared,
		client,
		server,
	})
}

fn role_globs(fields: &mut Fields<'_>, role: Role) -> Result<Vec<Glob>, Refusal> {
	read_globs(fields, role.folder())
}

fn read_order(
	fields: &mut Fields<'_>,
	warnings: &mut Vec<Warning>,
) -> Result<Vec<OrderEntry>, Refusal> {
	let section = fields.key_path("order");
	let entries = fields.text_list("order")?.unwrap_or_default();
	let mut order = Vec::new();
	let mut has_marker = false;
	for entry in entries {
		if entry == ORDER_MARKER {
			if has_marker {
				warnings.push(Warning::SecondMarker);
			} else {
				order.push(OrderEntry::Marker);
			}
			has_marker = true;
		} else {
			let glob = Glob::parse(entry).map_err(|why| bad_glob(&section, entry, why))?;
			order.push(OrderEntry::File(glob));
		}
	}
	Ok(order)
}

fn read_load(fields: &mut Fields<'_>) -> Result<LuaLoad, Refusal> {
	match fields.text("load")? {
		None | Some("auto") => Ok(LuaLoad::Auto),
		Some("demand") => Ok(LuaLoad::Demand),
		Some(other) => Err(Refusal::new(
			RefusalKind::BadValue,
			format!("`lua.load` must be `auto` or `demand`, not `{other}`"),
		)),
	}
}

fn read_entry_file(fields: &mut Fields<'_>, key: &'static str) -> Result<Option<String>, Refusal> {
	let section = fields.key_path(key);
	let file = fields.text(key)?;
	if let Some(file) = file {
		check_module_folder(&section, file)?;
	}
	Ok(file.map(str::to_owned))
}

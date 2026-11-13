//! Writes the list of the start path's engine names that the client implements by hand, for `tests/oracle/ui/s0_names.py --still-missing`.
//!
//!     cargo run -p pz-lua-api --release --example s0_names_probe -- [--install DIR] [--names FILE] [--out FILE]
//!
//!     --install DIR   the game install whose Lua is booted (default: `[install] oracle` of `.local/config.toml`)
//!     --names FILE    the names the start path calls (default `.local/ui/u6-missing-names.json` of the repository)
//!     --out FILE      the output, one `Class.name` per line (default `.local/lua-api/implemented.txt`)
//!
//! A name counts as implemented when a hand-written class has the method or the static, a hand-written global function has the name, or the
//! Lua library (`math`, `table`, `string`) holds a function of it. A placeholder does not count.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::ExitCode;

use pz_core::local_config::repo_root;
use pz_lua::Value;
use pz_lua_api::{ClientStart, ImplementedApi, LuaHost};
use pz_probe_kit::config::oracle_install;
use pz_probe_kit::dump;
use serde_json::Value as Json;

const DEFAULT_NAMES: &str = ".local/ui/u6-missing-names.json";
const DEFAULT_OUT: &str = ".local/lua-api/implemented.txt";
const GLOBAL_CLASS: &str = "(global)";
/// The name of a constructor in the lists of names.
const CONSTRUCTOR: &str = "new";
/// The global functions of the client that are written in Lua over a placeholder of the API list (`pz-lua-classes`, `table_helpers`).
const OUR_GLOBAL_HELPERS: [&str; 1] = ["mergeTable"];
/// The classes of the names that are members of a Lua library table, and the table each one is.
const LIBRARIES: [(&str, &str); 4] =
	[("math", "math"), ("table", "table"), ("string", "string"), ("java.lang.String", "string")];

struct Options {
	install: Option<PathBuf>,
	names: PathBuf,
	out: PathBuf,
}

fn parse_options() -> Result<Options, String> {
	let mut options = Options {
		install: None,
		names: repo_root().join(DEFAULT_NAMES),
		out: repo_root().join(DEFAULT_OUT),
	};
	let mut args = std::env::args().skip(1);
	while let Some(flag) = args.next() {
		let value = PathBuf::from(args.next().ok_or(format!("{flag} needs a value"))?);
		match flag.as_str() {
			"--install" => options.install = Some(value),
			"--names" => options.names = value,
			"--out" => options.out = value,
			other => return Err(format!("unknown option {other}")),
		}
	}
	Ok(options)
}

/// The class name without its package and without the class it is nested in.
fn short_name(class: &str) -> &str {
	let last = class.rsplit('.').next().unwrap_or(class);
	last.rsplit('$').next().unwrap_or(last)
}

fn read_names(path: &PathBuf) -> Result<Vec<(String, String)>, String> {
	let text = std::fs::read_to_string(path).map_err(|why| format!("{}: {why}", path.display()))?;
	let json: Json = serde_json::from_str(&text).map_err(|why| why.to_string())?;
	let mut names = BTreeSet::new();
	for classes in json.as_object().into_iter().flat_map(|screens| screens.values()) {
		for (class, members) in classes.as_object().into_iter().flatten() {
			for member in members.as_array().into_iter().flatten().filter_map(Json::as_str) {
				names.insert((class.clone(), member.to_owned()));
			}
		}
	}
	Ok(names.into_iter().collect())
}

fn is_hand_written_member(
	api: &ImplementedApi,
	class: &str,
	member: &str,
) -> bool {
	if class == GLOBAL_CLASS {
		return api.global_functions.iter().any(|name| name == member);
	}
	api.classes.iter().filter(|c| short_name(&c.long_name) == short_name(class)).any(|c| {
		let has = |list: &[String]| list.iter().any(|name| name == member);
		has(&c.methods) || has(&c.statics) || (member == CONSTRUCTOR && c.has_constructor)
	})
}

/// Whether a global function exists in the VM and is no placeholder of the API list: a function the shipped Lua or the VM defines, or a helper of ours.
fn is_defined_global(
	host: &LuaHost,
	name: &str,
) -> bool {
	let is_function = matches!(host.lua().globals().get_str(name), Ok(Value::Function(_)));
	let placeholder = host.installed().global_functions.iter().any(|(listed, _)| listed == name);
	is_function && (!placeholder || OUR_GLOBAL_HELPERS.contains(&name))
}

fn is_library_function(
	host: &LuaHost,
	class: &str,
	member: &str,
) -> bool {
	let Some((_, table)) = LIBRARIES.iter().find(|(name, _)| *name == class) else {
		return false;
	};
	let Ok(Value::Table(library)) = host.lua().globals().get_str(table) else {
		return false;
	};
	matches!(library.get_str(member), Ok(Value::Function(_)))
}

fn run(options: &Options) -> Result<(), String> {
	let install = match &options.install {
		Some(path) => path.clone(),
		None => oracle_install()?,
	};
	let host = LuaHost::boot_client(&install, None, &ClientStart::default())?;
	let names = read_names(&options.names)?;
	let implemented: Vec<String> = names
		.iter()
		.filter(|(class, member)| {
			is_hand_written_member(host.implemented(), class, member)
				|| is_library_function(&host, class, member)
				|| (class == GLOBAL_CLASS && is_defined_global(&host, member))
		})
		.map(|(class, member)| format!("{class}.{member}"))
		.collect();
	dump::write_lines(&options.out, implemented.iter().map(String::as_str))?;
	println!(
		"{} of {} names implemented: {}",
		implemented.len(),
		names.len(),
		options.out.display()
	);
	Ok(())
}

fn main() -> ExitCode {
	match parse_options().and_then(|options| run(&options)) {
		Ok(()) => ExitCode::SUCCESS,
		Err(why) => {
			eprintln!("{why}");
			ExitCode::FAILURE
		}
	}
}

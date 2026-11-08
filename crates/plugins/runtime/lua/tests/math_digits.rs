//! The math library against the recorded results of the game's JRE (spec lua.vm.math.results.001, rules M1 to M5,
//! `spec/lua-vm/expected/math-results.tsv`, 1,850 rows), in the booted VM.
//!
//! The game returns the JRE's intrinsic `Math` results, which the C library does not reproduce on every input and which
//! cannot be ported without copying GPL code. The VM computes `sin cos tan asin acos atan atan2 sinh cosh tanh exp log
//! log10 pow ^` with the fdlibm routines (patch 0045), the JRE's `StrictMath`, which are the nearest permissively licensed
//! results. The last digit of some results therefore differs. This test pins which functions agree with the game on
//! every recorded input and how many inputs differ for the others, so a change in the VM's math shows up here and the
//! difference stays documented (docs/parity/fixes.md, "Math digits"). The per-row version, in compiled code too, is
//! `crates/lua/tests/math_results.rs`.

use std::collections::BTreeMap;
use std::path::Path;

use pz_lua::{Lua, LuaOptions};
use pz_lua_api::boot_dedicated_server;

const RECORDED: &str = include_str!("../../../../../spec/lua-vm/expected/math-results.tsv");

/// Functions whose results equal the game's on every recorded input.
const EXACT: &[&str] = &[
	"abs", "ceil", "floor", "sqrt", "fmod", "ldexp", "deg", "rad", "asin", "acos", "atan", "atan2",
	"sinh", "cosh", "sin",
];

/// The documented last-digit differences: function and the number of recorded inputs that differ.
const DIFFERENT: &[(&str, usize)] = &[
	("cos", 4),
	("tan", 3),
	("exp", 2),
	("log", 1),
	("log10", 4),
	("tanh", 2),
	("pow", 1),
	("^", 1),
];

fn booted_vm() -> Lua {
	let root = std::env::temp_dir().join(format!("pz-lua-api-math-{}", std::process::id()));
	let _ = std::fs::remove_dir_all(&root);
	std::fs::create_dir_all(&root).unwrap();
	std::fs::write(root.join("stdlib.lua"), "").unwrap();
	let lua = Lua::new(LuaOptions {
		jit: false,
	})
	.unwrap();
	boot_dedicated_server(&lua, Path::new(&root)).unwrap();
	let _ = std::fs::remove_dir_all(&root);
	lua
}

fn number_literal(text: &str) -> String {
	match text {
		"NaN" => "(0/0)".to_string(),
		"Infinity" => "math.huge".to_string(),
		"-Infinity" => "(-math.huge)".to_string(),
		other => format!("({other})"),
	}
}

fn expression(
	function: &str,
	arguments: &str,
) -> String {
	let args: Vec<String> = arguments.split(' ').map(number_literal).collect();
	if function == "^" {
		return format!("{} ^ {}", args[0], args[1]);
	}
	format!("math.{function}({})", args.join(", "))
}

/// For each function: how many recorded rows the VM answers differently, and how many rows there are.
fn differences() -> BTreeMap<String, (usize, usize)> {
	let lua = booted_vm();
	let mut result: BTreeMap<String, (usize, usize)> = BTreeMap::new();
	for line in RECORDED.lines().filter(|l| !l.starts_with('#')) {
		let mut columns = line.split('\t');
		let function = columns.next().unwrap();
		let arguments = columns.next().unwrap();
		let expected = columns.next().unwrap();
		let code = format!("return tostring({})", expression(function, arguments));
		let got = lua
			.eval(&code, "=math")
			.ok()
			.and_then(|v| v.first().and_then(|v| v.as_text()))
			.unwrap_or_else(|| "error".to_string());
		let entry = result.entry(function.to_string()).or_default();
		entry.1 += 1;
		if got != expected {
			entry.0 += 1;
		}
	}
	result
}

#[test]
fn functions_that_agree_with_the_game_on_every_recorded_input() {
	let found = differences();
	for function in EXACT {
		let (different, total) = found[*function];
		assert_eq!(different, 0, "math.{function}: {different} of {total} differ");
	}
}

#[test]
fn the_documented_last_digit_differences_stay_where_they_are() {
	let found = differences();
	for (function, count) in DIFFERENT {
		assert_eq!(found[*function].0, *count, "math.{function}");
	}
}

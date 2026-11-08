//! Rule M1 of `spec/lua-vm/math-functions.md`: which double each math function returns. The rows are the 1,850 measured
//! results in `spec/lua-vm/expected/math-results.tsv`; a result is compared as the text `tostring` gives.
//!
//! The VM uses the fdlibm routines (patch 0045), which are the JRE's `StrictMath`. The game's results are the JRE's
//! fast `Math` routines, which differ from `StrictMath` in the last digit on a few inputs. Those rows are listed in
//! `KNOWN_DIFFERENCES`: a documented last-digit difference, not parity. A row that differs and is not in the list fails,
//! and so does a result that changes between the interpreter and compiled code.

use std::collections::BTreeMap;

use pz_lua::{Lua, LuaOptions};

const EXPECTED: &str = concat!(
	env!("CARGO_MANIFEST_DIR"),
	"/../../../spec/lua-vm/expected/math-results.tsv"
);

/// Compiled-loop length: far above the compiler's trigger, so the measured call runs as machine code.
const LOOP_ROUNDS: u32 = 200;

/// Rows where fdlibm and the game's JRE routine differ in the last digit: `function`, `arguments`.
const KNOWN_DIFFERENCES: [(&str, &str); 18] = [
	("cos", "1.0E15"),
	("cos", "0.1"),
	("cos", "6"),
	("cos", "1000"),
	("tan", "1.0E22"),
	("tan", "4"),
	("tan", "7"),
	("exp", "1"),
	("exp", "-10"),
	("log", "3"),
	("tanh", "0.7"),
	("tanh", "0.5235987755982988"),
	("log10", "3.141592653589793"),
	("log10", "0.5235987755982988"),
	("log10", "1.000001"),
	("log10", "0.75"),
	("pow", "7 -2"),
	("^", "7 -2"),
];

struct Row {
	function: String,
	arguments: String,
	expected: String,
}

/// The rows this file checks: every function the VM itself provides. `fmod` and `ldexp` follow the game's rules in the
/// library shim of `pz-lua-api` (spec rules M4 and M5), not in the VM.
fn rows() -> Vec<Row> {
	let text = std::fs::read_to_string(EXPECTED).expect("read math-results.tsv");
	text.lines()
		.filter(|line| !line.starts_with('#') && !line.is_empty())
		.filter(|line| !line.starts_with("fmod\t") && !line.starts_with("ldexp\t"))
		.map(|line| {
			let mut fields = line.split('\t');
			Row {
				function: fields.next().unwrap().to_string(),
				arguments: fields.next().unwrap().to_string(),
				expected: fields.next().unwrap().to_string(),
			}
		})
		.collect()
}

fn vm(jit: bool, hot: bool) -> Lua {
	let lua = Lua::new(LuaOptions { jit }).expect("create VM");
	if hot && cfg!(feature = "jit") {
		lua.exec("jit.opt.start('hotloop=1', 'hotexit=2')", "=setup")
			.unwrap();
	}
	lua
}

fn modes() -> [Lua; 3] {
	[vm(false, false), vm(true, false), vm(true, true)]
}

fn lua_string(text: &str) -> String {
	format!("{text:?}")
}

/// The Lua expression that calls `function` on the argument names `a` and `b` (only the arguments the row has).
fn call_text(function: &str, two_arguments: bool) -> String {
	match (function, two_arguments) {
		("^", _) => "a ^ b".to_string(),
		(name, true) => format!("math.{name}(a, b)"),
		(name, false) => format!("math.{name}(a)"),
	}
}

fn has_two_arguments(row: &Row) -> bool {
	row.arguments.contains(' ')
}

/// Chunk that runs every row through a loop of `LOOP_ROUNDS` calls (one loop per function, arguments from variables)
/// and returns one line per row: the function, the arguments and the text of the last result.
fn variable_argument_chunk(rows: &[Row]) -> String {
	let mut chunk = String::from("local out = {}\nlocal loops = {}\n");
	let mut seen = BTreeMap::new();
	for row in rows {
		seen.insert(row.function.as_str(), has_two_arguments(row));
	}
	for (function, two_arguments) in &seen {
		chunk += &format!(
			"loops[{}] = function(a, b) local r for i = 1, {LOOP_ROUNDS} do r = {} end return r end\n",
			lua_string(function),
			call_text(function, *two_arguments)
		);
	}
	for row in rows {
		let mut numbers = row.arguments.split(' ');
		let first = numbers.next().unwrap();
		let second = numbers.next().map_or("nil".to_string(), lua_string);
		chunk += &format!(
			"out[#out + 1] = {} .. '\\t' .. {} .. '\\t' .. tostring(loops[{}](tonumber({}), tonumber({})))\n",
			lua_string(&row.function),
			lua_string(&row.arguments),
			lua_string(&row.function),
			lua_string(first),
			second
		);
	}
	chunk + "return table.concat(out, '\\n')"
}

/// Rows whose arguments are written into the source as constants, so that compiled code folds the call at compile time.
fn constant_argument_chunk(rows: &[Row]) -> String {
	let mut chunk = String::from("local out = {}\n");
	for row in rows {
		if row.arguments.contains("inf") || row.arguments.contains("nan") {
			continue;
		}
		let arguments: Vec<&str> = row.arguments.split(' ').collect();
		let expression = match row.function.as_str() {
			"^" => format!("({}) ^ ({})", arguments[0], arguments[1]),
			name => format!("math.{name}({})", arguments.join(", ")),
		};
		chunk += &format!(
			"out[#out + 1] = {} .. '\\t' .. {} .. '\\t' .. tostring((function() local r for i = 1, {LOOP_ROUNDS} do r = {expression} end return r end)())\n",
			lua_string(&row.function),
			lua_string(&row.arguments),
		);
	}
	chunk + "return table.concat(out, '\\n')"
}

fn run_lines(lua: &Lua, chunk: &str) -> Vec<String> {
	let values = lua.eval(chunk, "=math_rows").expect("run the chunk");
	let text = values[0].as_text().expect("a text result");
	text.lines().map(str::to_string).collect()
}

/// Rows of `lines` (function, arguments, result text) that differ from the expected result, as `function arguments`.
fn differing_rows(lines: &[String], rows: &[Row]) -> Vec<(String, String)> {
	let expected: BTreeMap<(&str, &str), &str> = rows
		.iter()
		.map(|row| {
			(
				(row.function.as_str(), row.arguments.as_str()),
				row.expected.as_str(),
			)
		})
		.collect();
	let mut differing = Vec::new();
	for line in lines {
		let fields: Vec<&str> = line.split('\t').collect();
		if expected[&(fields[0], fields[1])] != fields[2] {
			differing.push((fields[0].to_string(), fields[1].to_string()));
		}
	}
	differing.sort();
	differing.dedup();
	differing
}

fn known_differences() -> Vec<(String, String)> {
	let mut known: Vec<(String, String)> = KNOWN_DIFFERENCES
		.iter()
		.map(|(function, arguments)| (function.to_string(), arguments.to_string()))
		.collect();
	known.sort();
	known
}

/// Every differing row must be a known one. (A known row that now agrees is fine: the list only grows smaller.)
fn assert_only_known_rows_differ(differing: &[(String, String)], mode: &str) {
	let known = known_differences();
	let unknown: Vec<_> = differing
		.iter()
		.filter(|row| !known.contains(row))
		.collect();
	assert!(
		unknown.is_empty(),
		"{mode}: rows that differ from math-results.tsv and are not documented: {unknown:?}"
	);
}

#[test]
fn results_equal_the_measured_rows_except_the_documented_last_digit_differences() {
	let rows = rows();
	let chunk = variable_argument_chunk(&rows);
	for (index, lua) in modes().iter().enumerate() {
		let lines = run_lines(lua, &chunk);
		assert_eq!(lines.len(), rows.len());
		let differing = differing_rows(&lines, &rows);
		assert_only_known_rows_differ(&differing, &format!("mode {index}"));
	}
}

#[test]
fn compiled_code_returns_the_same_texts_as_the_interpreter() {
	let rows = rows();
	let variable = variable_argument_chunk(&rows);
	let constant = constant_argument_chunk(&rows);
	let [interpreter, compiled, compiled_at_once] = modes();
	for chunk in [&variable, &constant] {
		let reference = run_lines(&interpreter, chunk);
		assert_eq!(run_lines(&compiled, chunk), reference);
		assert_eq!(run_lines(&compiled_at_once, chunk), reference);
	}
}

#[test]
fn folded_constant_calls_equal_the_measured_rows_except_the_documented_ones() {
	let rows = rows();
	let chunk = constant_argument_chunk(&rows);
	for (index, lua) in modes().iter().enumerate() {
		let differing = differing_rows(&run_lines(lua, &chunk), &rows);
		assert_only_known_rows_differ(&differing, &format!("constants, mode {index}"));
	}
}

//! `string.format` of numbers: the digits of `%e`, `%f` and `%g` (spec `lua.vm.format.fixed-general.001`, rules F1 to F9 of
//! `spec/lua-vm/number-format.md`). The expected strings are the measured ones: `expected/number-format.tsv` (the
//! `%.17g %.15g %.16g %.17f` text of 943 distinct doubles) and the float rows of `expected/format-grid.tsv`.
//!
//! The code under test is the ported number-format module of the VM (patch 0046, origin: ported).
//! Rule F9, the format that never returns in the original, is a documented limit here: see
//! `tiny_values_return_exact_digits_instead_of_hanging`.

use pz_lua::{Lua, LuaError, LuaOptions};

const DIGITS: &str = concat!(
	env!("CARGO_MANIFEST_DIR"),
	"/../../../spec/lua-vm/expected/number-format.tsv"
);
const GRID: &str = concat!(
	env!("CARGO_MANIFEST_DIR"),
	"/../../../spec/lua-vm/expected/format-grid.tsv"
);

/// The 23 values of probe `n01_format`, in the order of the rows of the grid file.
const GRID_VALUES: &str = "0, 1, -1, 0.5, 0.1, 1/3, 2/3, 123.456, 1234567.891, 1e-5, 0.000123456, 12345678, 1e15, \
	3.14159265358979, 2.5, 0.05, 99.99, 0.99999, 1e21, 5e-7, 100, 1e5, 123456789.123";

/// Compiled-loop length: far above the compiler's trigger, so the format call runs as machine code.
const LOOP_ROUNDS: u32 = 200;

/// The first characters of the error text that the grid file records (it cut the text at 40 characters).
const INDEX_ERROR_PREFIX: &str = "java.lang.ArrayIndexOutOfBoundsException";

/// One conversion of one value: the format, the value as Lua source, the expected text.
struct Case {
	format: String,
	value: String,
	expected: String,
}

fn digit_cases() -> Vec<Case> {
	let text = std::fs::read_to_string(DIGITS).expect("read number-format.tsv");
	let formats = ["%.17g", "%.15g", "%.16g", "%.17f"];
	let mut cases = Vec::new();
	for line in text
		.lines()
		.filter(|l| !l.starts_with('#') && !l.is_empty())
	{
		let fields: Vec<&str> = line.split('\t').collect();
		for (format, expected) in formats.iter().zip(&fields[1..]) {
			cases.push(Case {
				format: format.to_string(),
				value: format!("tonumber({:?})", fields[0]),
				expected: expected.to_string(),
			});
		}
	}
	cases
}

/// The float rows of the grid file (the integer rows `FMTI` and the `%#x` row follow earlier rules, not this module).
fn grid_cases() -> Vec<Case> {
	let text = std::fs::read_to_string(GRID).expect("read format-grid.tsv");
	let values: Vec<&str> = GRID_VALUES.split(", ").collect();
	let mut cases = Vec::new();
	for line in text.lines().filter(|l| l.starts_with("FMT ")) {
		let (format, results) = line[4..].split_once(" => ").expect("a row of the grid");
		if format == "%#x" {
			continue;
		}
		let results: Vec<&str> = results.split(" ; ").collect();
		assert_eq!(results.len(), values.len(), "{format}");
		for (value, expected) in values.iter().zip(results) {
			cases.push(Case {
				format: format.to_string(),
				value: value.to_string(),
				expected: expected.to_string(),
			});
		}
	}
	cases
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

/// Lua source that formats every case in a loop of `LOOP_ROUNDS` calls (format text as a constant, value computed by a
/// function) and returns one line per case: the text, or `ERR:` and the start of the error.
fn variable_value_chunk(cases: &[Case]) -> String {
	let mut chunk = String::from("local out = {}\nlocal loops = {}\n");
	let mut formats: Vec<&str> = cases.iter().map(|c| c.format.as_str()).collect();
	formats.sort();
	formats.dedup();
	for (index, format) in formats.iter().enumerate() {
		chunk += &format!(
			"loops[{index}] = function(v) local r for i = 1, {LOOP_ROUNDS} do r = string.format({format:?}, v) end return r end\n"
		);
	}
	for case in cases {
		let index = formats.iter().position(|f| *f == case.format).unwrap();
		chunk += &format!(
			"do local ok, s = pcall(loops[{index}], {}) out[#out + 1] = ok and s or ('ERR:' .. tostring(s):sub(1, 40)) end\n",
			case.value
		);
	}
	chunk + "return table.concat(out, '\\n')"
}

/// The Lua source of a number constant for a value given as `tonumber("<text>")` or as source.
fn lua_constant(value: &str) -> String {
	let Some(text) = value
		.strip_prefix("tonumber(\"")
		.and_then(|t| t.strip_suffix("\")"))
	else {
		return value.to_string();
	};
	match text {
		"nan" => "0/0".to_string(),
		"inf" => "1/0".to_string(),
		"-inf" => "-1/0".to_string(),
		number => number.to_string(),
	}
}

/// Same, with the value written into the source as a number constant, so compiled code folds the call at compile time.
fn constant_value_chunk(cases: &[Case]) -> String {
	let mut chunk = String::from("local out = {}\n");
	for case in cases {
		let value = lua_constant(&case.value);
		chunk += &format!(
			"do local ok, s = pcall(function() local r for i = 1, {LOOP_ROUNDS} do r = string.format({:?}, ({value})) end return r end) out[#out + 1] = ok and s or ('ERR:' .. tostring(s):sub(1, 40)) end\n",
			case.format
		);
	}
	chunk + "return table.concat(out, '\\n')"
}

fn run_lines(lua: &Lua, chunk: &str) -> Vec<String> {
	let values = lua.eval(chunk, "=number_format").expect("run the chunk");
	let text = values[0].as_text().expect("a text result");
	text.split('\n').map(str::to_string).collect()
}

/// An expected text that is an error row (`ERR` in the digits file, `ERR:` and the start of the error in the grid).
fn expected_is_error(expected: &str) -> bool {
	expected == "ERR" || expected.starts_with("ERR:")
}

/// Cases whose line differs from the expected text, as `format value: got, expected`.
fn differences(cases: &[Case], lines: &[String]) -> Vec<String> {
	assert_eq!(cases.len(), lines.len());
	cases
		.iter()
		.zip(lines)
		.filter(|(case, line)| {
			if expected_is_error(&case.expected) {
				!line.starts_with(&format!("ERR:{INDEX_ERROR_PREFIX}"))
			} else {
				**line != case.expected
			}
		})
		.map(|(case, line)| {
			format!(
				"{} {}: {line:?}, expected {:?}",
				case.format, case.value, case.expected
			)
		})
		.collect()
}

fn assert_all_agree(cases: &[Case], lua: &Lua, chunk: &str, what: &str) {
	let lines = run_lines(lua, chunk);
	let differing = differences(cases, &lines);
	assert!(
		differing.is_empty(),
		"{what}: {} of {} strings differ, first: {:?}",
		differing.len(),
		cases.len(),
		&differing[..differing.len().min(8)]
	);
}

#[test]
fn digits_of_943_doubles_equal_the_measured_strings() {
	let cases = digit_cases();
	assert_eq!(cases.len(), 943 * 4);
	let chunk = variable_value_chunk(&cases);
	for (index, lua) in modes().iter().enumerate() {
		assert_all_agree(&cases, lua, &chunk, &format!("digits, mode {index}"));
	}
}

#[test]
fn the_format_grid_rows_equal_the_measured_strings() {
	let cases = grid_cases();
	assert!(cases.len() >= 368, "{} cases", cases.len());
	let chunk = variable_value_chunk(&cases);
	for (index, lua) in modes().iter().enumerate() {
		assert_all_agree(&cases, lua, &chunk, &format!("grid, mode {index}"));
	}
}

#[test]
fn constant_arguments_folded_by_compiled_code_equal_the_measured_strings() {
	let mut cases = digit_cases();
	cases.extend(grid_cases());
	let chunk = constant_value_chunk(&cases);
	for (index, lua) in modes().iter().enumerate() {
		assert_all_agree(&cases, lua, &chunk, &format!("constants, mode {index}"));
	}
}

#[test]
fn an_integer_part_of_about_1e22_raises_the_index_error() {
	for lua in modes() {
		let error = lua
			.eval(
				"return string.format('%.17f', 1.0506882097005864e+22)",
				"=t",
			)
			.unwrap_err();
		let LuaError::Runtime { message, .. } = &error else {
			panic!("expected a runtime error, got {error:?}");
		};
		assert!(message.starts_with(INDEX_ERROR_PREFIX), "{message}");
		assert!(
			lua.eval("return pcall(string.format, '%.20f', 1234567.891)", "=t")
				.unwrap()[0]
				.as_bool()
				== Some(false)
		);
	}
}

/// Rule F9 is a defect of the original (a conversion that never returns). Here it is a documented limit: a `%g` value
/// whose power of ten overflows prints its exact digits, as C does, and returns at once.
#[test]
fn tiny_values_return_exact_digits_instead_of_hanging() {
	let cases = [
		("%g", "1e-300", "1e-300"),
		("%.17g", "1e-300", "1e-300"),
		("%.17g", "5e-324", "4.9406564584124654e-324"),
		("%.17g", "2.5e-310", "2.5000000000000171e-310"),
	];
	for lua in modes() {
		for (format, value, expected) in cases {
			let out = lua
				.eval(&format!("return string.format({format:?}, {value})"), "=t")
				.unwrap();
			assert_eq!(
				out[0].as_text().as_deref(),
				Some(expected),
				"{format} {value}"
			);
		}
	}
}

#[test]
fn widths_flags_and_defaults_place_the_digits() {
	let lua = vm(true, false);
	let out = lua
		.eval(
			"return string.format('[%8.2f][%-8.2f][%+.1e][%08.3f][%G][% g]', 3.14159, 3.14159, 12345.6789, -3.14159, 0.000001234, 5)",
			"=t",
		)
		.unwrap();
	assert_eq!(
		out[0].as_text().as_deref(),
		Some("[    3.14][3.14    ][+1.2e+04][-003.142][1.234E-06][ 5]")
	);
}

#[test]
fn non_finite_numbers_keep_their_words() {
	let lua = vm(true, false);
	let out = lua
		.eval(
			"return string.format('%f %g %e %5.1f', 1/0, -1/0, 0/0, 1/0)",
			"=t",
		)
		.unwrap();
	assert_eq!(out[0].as_text().as_deref(), Some("inf -inf nan   inf"));
}

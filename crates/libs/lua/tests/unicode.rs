//! Strings are sequences of UTF-16 units (spec/lua-vm/unicode-strings.md): the text that crosses the Rust boundary,
//! the lexer's rules for literals, and the string library, with the JIT off, on, and compiling every loop at once.
//! The full rule-by-rule suite (every unit, the recorded UTF-8 table) is `spikes/luajit-patches/tests/patch_units.lua.in`.

use pz_lua::{Lua, LuaOptions, Value, units};

fn lua(jit: bool) -> Lua {
	Lua::new(LuaOptions { jit }).expect("create VM")
}

/// The same chunk in the three JIT modes; the results must be equal.
fn all_modes(source: &str) -> Vec<Vec<Value>> {
	let mut results = Vec::new();
	for (jit, hot) in [(false, false), (true, false), (true, true)] {
		let lua = lua(jit);
		if hot && cfg!(feature = "jit") {
			lua.exec("jit.opt.start('hotloop=1', 'hotexit=2')", "=setup")
				.unwrap();
		}
		results.push(lua.eval(source, "=unicode").unwrap());
	}
	results
}

fn numbers(values: &[Value]) -> Vec<f64> {
	values
		.iter()
		.map(|v| v.as_number().expect("a number"))
		.collect()
}

#[test]
fn rust_text_arrives_as_units_and_returns_as_text() {
	let lua = lua(true);
	let f = lua.load("return #..., (...):byte(1, -1)", "=f").unwrap();
	let out = f.call(&[Value::text("a\u{e9}\u{20ac}\u{1F600}")]).unwrap();
	// a, e acute, euro, and the emoji as two surrogate units.
	assert_eq!(numbers(&out), [5.0, 97.0, 233.0, 8364.0, 55357.0, 56832.0]);
	let echo = lua
		.load("return ...", "=echo")
		.unwrap()
		.call(&[Value::text("h\u{e9}\u{1F600}")])
		.unwrap();
	assert_eq!(echo[0].as_text().as_deref(), Some("h\u{e9}\u{1F600}"));
}

#[test]
fn a_lone_surrogate_is_a_question_mark_outside() {
	let lua = lua(true);
	let out = lua
		.eval("return 'a' .. string.char(55357) .. 'b'", "=s")
		.unwrap();
	assert_eq!(out[0].as_text().as_deref(), Some("a?b"));
	assert_eq!(
		units::decode_file(&units::encode_text("x\u{e9}")),
		"x\u{e9}".as_bytes()
	);
}

#[test]
fn a_file_is_read_as_utf8_with_the_replacement_character() {
	let lua = lua(true);
	// A raw e acute in the Lua text becomes U+FFFD in a literal (rule U20); an escaped one survives.
	let raw = lua
		.load_file_bytes("return '\u{e9}', '\\195\\169'".as_bytes(), "=raw")
		.unwrap()
		.call(&[])
		.unwrap();
	assert_eq!(raw[0].as_text().as_deref(), Some("\u{FFFD}"));
	assert_eq!(raw[1].as_text().as_deref(), Some("\u{e9}"));
	// A byte order mark makes the file fail to load.
	let with_bom = b"\xEF\xBB\xBFreturn 1";
	let err = lua
		.load_file_bytes(with_bom, "=bom")
		.err()
		.expect("a file with a BOM does not load");
	assert!(
		err.to_string()
			.contains("Index 65022 out of bounds for length 31"),
		"{err}"
	);
	// A malformed byte in a comment is harmless.
	let ok = lua
		.load_file_bytes(b"-- caf\xE9\nreturn 7", "=comment")
		.unwrap()
		.call(&[])
		.unwrap();
	assert_eq!(ok[0].as_number(), Some(7.0));
}

#[test]
fn the_string_library_counts_units_in_every_jit_mode() {
	let source = include_str!("../lua/tests/string_units.lua");
	let results = all_modes(source);
	for pair in results.windows(2) {
		assert_eq!(numbers(&pair[0]), numbers(&pair[1]), "the JIT modes agree");
	}
	let out = numbers(&results[0]);
	assert_eq!(out[1], 5.0, "five units");
	assert_eq!(
		&out[2..5],
		[3.0, 5.0, 5.0],
		"find, gsub count and the width of a five unit string"
	);
	assert_eq!(&out[5..9], [233.0, 8364.0, 55357.0, 56832.0]);
}

#[test]
fn case_conversion_follows_the_jre() {
	let lua = lua(true);
	let out = lua
		.eval(
			"return ('\\195\\159'):upper(), (string.char(913, 931)):lower() == string.char(945, 962), #('\\195\\159'):upper()",
			"=case",
		)
		.unwrap();
	assert_eq!(out[0].as_text().as_deref(), Some("SS"));
	assert_eq!(out[1].as_bool(), Some(true));
	assert_eq!(out[2].as_number(), Some(2.0));
}

/// A hot loop that calls `find` on text with a non-ASCII unit gives the same positions in every JIT mode (patch 0048): compiled code used to count bytes.
#[test]
fn plain_find_in_compiled_code_counts_units() {
	let source = "
		local text = 'Ana Garc\u{ed}a de la Vega'
		local first
		for round = 1, 3000 do
			local a, b = string.find(text, ' ', 5, true)
			local c = string.match(text, 'de la', 5)
			local seen = a .. ',' .. b .. ',' .. tostring(c)
			if round == 1 then first = seen elseif seen ~= first then return 'differs at ' .. round .. ': ' .. seen .. ' against ' .. first end
		end
		return first
	";
	for results in all_modes(source) {
		assert_eq!(results[0].as_text().as_deref(), Some("11,11,de la"));
	}
}

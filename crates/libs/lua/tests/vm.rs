//! The VM binding: running chunks, errors, Rust functions, and the patched LuaJIT's behaviour with the JIT on and off.

use pz_lua::{Lua, LuaError, LuaOptions, Value};

fn lua(jit: bool) -> Lua {
	Lua::new(LuaOptions { jit }).expect("create VM")
}

fn number(values: &[Value]) -> f64 {
	values[0].as_number().expect("a number result")
}

#[test]
fn runs_a_chunk_and_returns_values() {
	let lua = lua(true);
	let out = lua.eval("return 1 + 2, 'x', true, nil", "=t").unwrap();
	assert_eq!(out.len(), 4);
	assert_eq!(out[0].as_number(), Some(3.0));
	assert_eq!(out[1].as_text().as_deref(), Some("x"));
	assert_eq!(out[2].as_bool(), Some(true));
	assert!(out[3].is_nil());
}

#[test]
fn syntax_error_names_the_chunk() {
	let lua = lua(true);
	match lua.load("x = = 1", "@broken.lua") {
		Err(LuaError::Syntax { chunk, message }) => {
			assert_eq!(chunk, "@broken.lua");
			assert!(message.contains("broken.lua:1"), "{message}");
		}
		_ => panic!("expected a syntax error"),
	}
}

#[test]
fn runtime_error_carries_message_value_and_traceback() {
	let lua = lua(true);
	let error = lua
		.exec(
			"local function inner() error('boom') end\nlocal function outer() inner() end\nouter()",
			"@t.lua",
		)
		.unwrap_err();
	let LuaError::Runtime {
		message, traceback, ..
	} = &error
	else {
		panic!("expected a runtime error, got {error:?}");
	};
	assert!(message.contains("boom"), "{message}");
	assert!(
		traceback.contains("inner") && traceback.contains("outer"),
		"{traceback}"
	);
}

#[test]
fn error_values_that_are_tables_survive() {
	let lua = lua(true);
	let error = lua.exec("error({ code = 7 })", "=t").unwrap_err();
	let LuaError::Runtime { value, .. } = error else {
		panic!("expected a runtime error");
	};
	let table = value.as_table().expect("the raised table");
	assert_eq!(table.get_str("code").unwrap().as_number(), Some(7.0));
}

#[test]
fn the_vm_is_usable_after_an_error() {
	let lua = lua(true);
	assert!(lua.exec("error('first')", "=t").is_err());
	assert_eq!(number(&lua.eval("return 40 + 2", "=t").unwrap()), 42.0);
}

#[test]
fn a_rust_function_is_called_from_lua() {
	let lua = lua(true);
	let add = lua.create_function(|_, args| {
		let sum: f64 = args.iter().filter_map(Value::as_number).sum();
		Ok(vec![Value::Number(sum), Value::text("done")])
	});
	lua.globals().set_str("add", &Value::Function(add)).unwrap();
	let out = lua
		.eval("local s, t = add(1, 2, 3.5) return s, t", "=t")
		.unwrap();
	assert_eq!(out[0].as_number(), Some(6.5));
	assert_eq!(out[1].as_text().as_deref(), Some("done"));
}

#[test]
fn an_error_from_a_rust_function_is_catchable_in_lua() {
	let lua = lua(true);
	let fail = lua.create_function(|_, _| Err(LuaError::host("no good")));
	lua.globals()
		.set_str("fail", &Value::Function(fail))
		.unwrap();
	let out = lua
		.eval(
			"local ok, message = pcall(function() fail() end)
			 local _, direct = pcall(fail)
			 return ok, message, direct",
			"=t",
		)
		.unwrap();
	assert_eq!(out[0].as_bool(), Some(false));
	assert_eq!(
		out[1].as_text().as_deref(),
		Some("no good java.lang.RuntimeException")
	);
	// Aimed straight at an engine function, the message names it (spec E9).
	assert_eq!(
		out[2].as_text().as_deref(),
		Some("java.lang.RuntimeException no good in fail java.lang.RuntimeException")
	);
	let error = lua.exec("fail()", "=t").unwrap_err();
	assert_eq!(error.message(), "no good");
}

#[test]
fn a_panic_in_a_rust_function_becomes_a_lua_error() {
	let lua = lua(true);
	let panics = lua.create_function(|_, _| panic!("kaput"));
	lua.globals()
		.set_str("panics", &Value::Function(panics))
		.unwrap();
	let out = lua.eval("return pcall(panics)", "=t").unwrap();
	assert_eq!(out[0].as_bool(), Some(false));
	assert!(out[1].as_text().unwrap().contains("kaput"));
}

#[test]
fn a_rust_function_can_call_back_into_lua() {
	let lua = lua(true);
	let twice = lua.create_function(|_, args| {
		let Some(Value::Function(f)) = args.first() else {
			return Err(LuaError::host("function expected"));
		};
		let once = f.call(&[args[1].clone()])?;
		f.call(&once)
	});
	lua.globals()
		.set_str("twice", &Value::Function(twice))
		.unwrap();
	let out = lua
		.eval("return twice(function(x) return x * 3 end, 2)", "=t")
		.unwrap();
	assert_eq!(number(&out), 18.0);
}

#[test]
fn an_error_inside_a_callback_passes_through_rust_to_the_caller() {
	let lua = lua(true);
	let call = lua.create_function(|_, args| match args.first() {
		Some(Value::Function(f)) => f.call(&[]),
		_ => Ok(vec![]),
	});
	lua.globals()
		.set_str("call", &Value::Function(call))
		.unwrap();
	let error = lua
		.exec("call(function() error('deep') end)", "=t")
		.unwrap_err();
	assert!(error.message().contains("deep"), "{error}");
}

#[test]
fn table_access_runs_metamethods() {
	let lua = lua(true);
	let out = lua
		.eval(
			"return setmetatable({}, { __index = function(_, k) return k .. '!' end })",
			"=t",
		)
		.unwrap();
	let table = out[0].as_table().unwrap();
	assert_eq!(
		table.get_str("hi").unwrap().as_text().as_deref(),
		Some("hi!")
	);
}

#[test]
fn values_are_released_when_dropped() {
	let lua = lua(true);
	lua.collect_garbage();
	let before = lua.memory_kilobytes();
	for _ in 0..2000 {
		let table = lua.create_table();
		table
			.set_str("k", &Value::text("some text to hold"))
			.unwrap();
	}
	lua.collect_garbage();
	assert!(lua.memory_kilobytes() < before + 64);
}

/// Checks the series' observable rules (spec: docs/design/lua.md "Choice"): Java-style number text, `%` with
/// Java signs, and `pairs` in insertion order.
const PATCHED_SEMANTICS: &str = include_str!("../lua/tests/patched_semantics.lua");

const EXPECTED_PATCHED_SEMANTICS: &str = "1.0E14 0.30000000000000004 true zeta,alpha,mid,10,beta";

#[test]
fn the_patched_vm_semantics_hold_with_the_jit_on_and_off() {
	for jit in [true, false] {
		let lua = lua(jit);
		let out = lua.eval(PATCHED_SEMANTICS, "=patched").unwrap();
		assert_eq!(
			out[0].as_text().as_deref(),
			Some(EXPECTED_PATCHED_SEMANTICS),
			"jit={jit}"
		);
	}
}

/// The rules of patches 0008 to 0016 (table length with holes, library edges, number and object text, error and
/// key rules), each written as the value the game printed in the probe battery.
const GAME_RULES: &str = include_str!("../lua/tests/game_rules.lua");

const EXPECTED_GAME_RULES: &str = "2 1 nil 2 0 4611686018427388000 ffffffff 0.00 9223372036854776000 \"a\\\"b\" 1,null 5.0 4.9E-324 inf 3 3 1true nil 1 Kahlua 0";

#[test]
fn the_game_rules_of_the_later_patches_hold_with_the_jit_on_off_and_hot() {
	for mode in ["off", "on", "hot"] {
		let lua = lua(mode != "off");
		if mode == "hot" && cfg!(feature = "jit") {
			lua.exec("jit.opt.start('hotloop=1', 'hotexit=2')", "=setup")
				.unwrap();
		}
		// A table.remove past the end, `%q`, find: the same text in every mode.
		let out = lua.eval(GAME_RULES, "=rules").unwrap();
		assert_eq!(
			out[0].as_text().as_deref(),
			Some(EXPECTED_GAME_RULES),
			"mode={mode}"
		);
	}
}

/// Lengths through pushes, pops, middle inserts and removes, nil stores and `rawset`, then a table with holes: one
/// counter says what `#t` must be while the table has none; the last number is the game's rule for the holey one
/// (patch 0008) and must not depend on the JIT (patches 0019 and 0020).
const LENGTH_RULES: &str = include_str!("../lua/tests/length_rules.lua");

#[test]
fn lengths_follow_the_counter_and_the_game_rule_with_the_jit_on_off_and_hot() {
	let mut seen = Vec::new();
	for mode in ["off", "on", "hot"] {
		let lua = lua(mode != "off");
		if mode == "hot" && cfg!(feature = "jit") {
			lua.exec("jit.opt.start('hotloop=1', 'hotexit=2')", "=setup")
				.unwrap();
		}
		let out = lua.eval(LENGTH_RULES, "=lengths").unwrap();
		seen.push(out[0].as_text().unwrap_or_default());
	}
	assert!(!seen[0].starts_with("bad"), "interpreted: {}", seen[0]);
	assert!(
		seen[0].ends_with(":9"),
		"the rule gives 9 for 1..10 without 5 and 10: {}",
		seen[0]
	);
	assert_eq!(seen[0], seen[1], "JIT on");
	assert_eq!(seen[0], seen[2], "every loop compiled");
}

#[test]
fn assert_and_chunk_names_follow_the_game() {
	let lua = lua(true);
	let out = lua
		.eval(
			"local a = select(2, pcall(function() assert(false) end)) \
			 local b = select(2, pcall(function() assert(nil, 'boom') end)) \
			 local c = select(2, pcall(function() assert(false, 42) end)) \
			 local _, d = loadstring('x = = 1') \
			 local _, e = loadstring('x = = 1', '=chunk') \
			 return a, b, c, d, e",
			"=rules",
		)
		.unwrap();
	let text = |i: usize| out[i].as_text().unwrap_or_default();
	assert!(text(0).starts_with("assertion failed"));
	assert_eq!(text(1), "boom");
	assert_eq!(out[2].as_number(), Some(42.0));
	assert_eq!(
		text(3),
		"[string \"x = = 1\"]:1: unexpected symbol near `=`"
	);
	assert_eq!(text(4), "=chunk:1: unexpected symbol near `=`");
}

#[test]
fn string_rules_that_need_no_unicode_hold_with_the_jit_on_and_off() {
	let source = "return string.rep('a', 3, '-'), ('a'):find('%g'), select(2, ('xg'):find('%g')), \
		 tonumber('12\\0'), ('12\\0\\0' + 1)";
	for jit in [false, true] {
		let out = lua(jit).eval(source, "=strings").unwrap();
		assert_eq!(out[0].as_text().as_deref(), Some("aaa"), "jit={jit}");
		assert!(matches!(out[1], Value::Nil), "%g matches only the letter g");
		assert_eq!(out[2].as_number(), Some(2.0));
		assert_eq!(out[3].as_number(), Some(12.0));
		assert_eq!(out[4].as_number(), Some(13.0));
	}
}

const HOT_LOOP: &str = include_str!("../lua/tests/hot_loop.lua");

#[test]
fn compiled_loops_give_the_same_results_as_interpreted_ones() {
	let interpreted = lua(false).eval(HOT_LOOP, "=hot").unwrap();
	let jit = lua(true);
	// Compile every loop at once, as the spike's `hot` mode does.
	if cfg!(feature = "jit") {
		jit.exec("jit.opt.start('hotloop=1', 'hotexit=2')", "=setup")
			.unwrap();
	}
	let compiled = jit.eval(HOT_LOOP, "=hot").unwrap();
	assert_eq!(interpreted[0].as_number(), compiled[0].as_number());
	assert_eq!(interpreted[1].as_number(), compiled[1].as_number());
	assert_eq!(interpreted[2].as_text(), compiled[2].as_text());
	assert_eq!(compiled[2].as_text().as_deref(), Some("k1k50"));
}

#[cfg(feature = "jit")]
#[test]
fn the_jit_runs_by_default_and_the_option_turns_it_off() {
	let status = |jit| lua(jit).eval("return (jit.status())", "=t").unwrap()[0].as_bool();
	assert_eq!(status(true), Some(true));
	assert_eq!(status(false), Some(false));
	assert!(LuaOptions::default().jit);
}

#[cfg(not(feature = "jit"))]
#[test]
fn a_build_without_the_jit_feature_never_runs_the_jit() {
	assert!(!LuaOptions::default().jit);
	let out = lua(true).eval("return (jit.status())", "=t").unwrap();
	assert_eq!(out[0].as_bool(), Some(false));
}

#[test]
fn rust_functions_and_errors_work_inside_compiled_loops() {
	for jit in [true, false] {
		let lua = lua(jit);
		if jit && cfg!(feature = "jit") {
			lua.exec("jit.opt.start('hotloop=1', 'hotexit=2')", "=setup")
				.unwrap();
		}
		let double = lua.create_function(|_, args| {
			let n = args.first().and_then(Value::as_number).unwrap_or(0.0);
			if n < 0.0 {
				return Err(LuaError::host("negative"));
			}
			Ok(vec![Value::Number(n * 2.0)])
		});
		lua.globals()
			.set_str("double", &Value::Function(double))
			.unwrap();
		let out = lua
			.eval(
				"local s, failures = 0, 0 \
				 for i = 1, 5000 do \
				   s = s + double(i) \
				   local ok = pcall(double, -i) \
				   if not ok then failures = failures + 1 end \
				 end \
				 return s, failures",
				"=t",
			)
			.unwrap();
		assert_eq!(out[0].as_number(), Some(25_005_000.0), "jit={jit}");
		assert_eq!(out[1].as_number(), Some(5000.0), "jit={jit}");
	}
}

#[test]
fn run_time_arithmetic_never_makes_minus_zero_in_every_jit_mode() {
	// Spec K1: only a constant written in the script is -0. A key made by arithmetic finds the key 0.
	let source = "
		local zero, hits = 0, 0
		local t = { [0] = 'zero' }
		local nzc = -0
		for i = 1, 400 do
			local k = ((i % 4 == 0) and math.ceil(-0.5)) or ((i % 4 == 1) and zero * -1) or ((i % 4 == 2) and -(zero + 4) % 2) or zero / -3
			if t[k] == 'zero' then hits = hits + 1 end
		end
		return hits, 1 / (zero * -1), 1 / nzc, t[nzc] == nil, 1 / (nzc * 1)
	";
	let mut seen = Vec::new();
	for (jit, hot) in [(false, false), (true, false), (true, true)] {
		let vm = lua(jit);
		if hot && cfg!(feature = "jit") {
			vm.exec("jit.opt.start('hotloop=1', 'hotexit=2')", "=setup")
				.unwrap();
		}
		let out = vm.eval(source, "=negzero").unwrap();
		assert_eq!(
			out[0].as_number(),
			Some(400.0),
			"every run-time zero finds t[0]"
		);
		assert_eq!(out[1].as_number(), Some(f64::INFINITY));
		assert_eq!(
			out[2].as_number(),
			Some(f64::NEG_INFINITY),
			"a constant -0 stays -0"
		);
		assert_eq!(out[3].as_bool(), Some(true));
		assert_eq!(out[4].as_number(), Some(f64::INFINITY));
		seen.push(out.iter().filter_map(Value::as_number).collect::<Vec<_>>());
	}
	assert!(seen.windows(2).all(|w| w[0] == w[1]));
}

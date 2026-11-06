//! `pcall`, `error` and `coroutine.resume` as Lua code sees them after a failure (spec lua.bridge.errors.001, E9),
//! on the cases of the recorded probe `.local/golden/bridge/b14_pcall.txt`. Value counts, types and the shapes of the
//! traceback and exception object are the oracle's; texts are compared exactly where the VM can produce the same
//! text, and the cases where the VM's own error wording differs are listed in `VM_WORDING_DIFFERS`.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use pz_lua::{
	ClassDef, ERROR_SUFFIX, Exception, HandleBits, Lua, LuaOptions, MethodDef, Overload, ParamType,
	Return, Value,
};

const LIST_KIND: u8 = 200;

fn list_class() -> ClassDef {
	let items: Rc<RefCell<HashMap<u64, Vec<String>>>> = Rc::default();
	let next_id = Rc::new(Cell::new(1u64));
	let mut class = ClassDef::new("ArrayList", "java.util.ArrayList");
	let make = move || {
		let id = next_id.get();
		next_id.set(id + 1);
		items.borrow_mut().insert(id, vec!["a".to_string()]);
		Return::Object {
			bits: HandleBits {
				raw: id,
				kind: LIST_KIND,
			},
			class: "ArrayList".into(),
		}
	};
	let make_sized = make.clone();
	class
		.constructors
		.push(Overload::new(&[], "void", move |_| Ok(make())));
	class
		.constructors
		.push(Overload::new(&[ParamType::Int], "void", move |call| {
			if call.int(0) < 0 {
				return Err(Exception(format!(
					"java.lang.IllegalArgumentException: Illegal Capacity: {}",
					call.int(0)
				)));
			}
			Ok(make_sized())
		}));
	class.methods.push(MethodDef::single(
		"get",
		Overload::new(&[ParamType::Int], "E", |call| {
			if call.int(0) == 0 {
				Ok(Return::Text("a".into()))
			} else {
				Err(Exception("IndexOutOfBoundsException".into()))
			}
		}),
	));
	class.methods.push(MethodDef::single(
		"size",
		Overload::new(&[], "int", |_| Ok(Return::Int(1))),
	));
	class
}

fn vm(jit: bool, hot: bool) -> Lua {
	let lua = Lua::new(LuaOptions { jit }).expect("create VM");
	if hot && cfg!(feature = "jit") {
		lua.exec("jit.opt.start('hotloop=1', 'hotexit=2')", "=setup")
			.unwrap();
	}
	lua.register_class(list_class()).unwrap();
	lua
}

/// The three JIT settings every rule is checked under.
fn modes() -> [Lua; 3] {
	[vm(false, false), vm(true, false), vm(true, true)]
}

/// Runs `code` and returns its results.
fn run(lua: &Lua, code: &str) -> Vec<Value> {
	lua.eval(code, "=t")
		.unwrap_or_else(|e| panic!("{code}: {e}"))
}

/// What the second value of a failed `pcall` is.
#[derive(Clone, Copy)]
enum Second {
	Text(&'static str),
	Number(f64),
	Boolean(bool),
	Nil,
	Table,
	Function,
	Userdata,
}

/// One failing `pcall` of the recorded probe: the second value, the first line of the traceback and the exception
/// text must be the recorded ones.
struct Case {
	name: &'static str,
	body: &'static str,
	second: Second,
	/// First line of the traceback text (without the line break), or `""` for an empty traceback.
	trace_first: &'static str,
	/// `tostring` of the exception object; `None` where the text depends on the address.
	exception: Option<&'static str>,
}

const SCRIPT: &str = "se.krka.kahlua.vm.KahluaException";
const RUNTIME: &str = "java.lang.RuntimeException";

const fn exact(
	name: &'static str,
	body: &'static str,
	second: Second,
	trace_first: &'static str,
	exception: Option<&'static str>,
) -> Case {
	Case {
		name,
		body,
		second,
		trace_first,
		exception,
	}
}

const CASES: &[Case] = &[
	exact(
		"error string",
		"error('boom')",
		Second::Text("boom"),
		"at error",
		Some("se.krka.kahlua.vm.KahluaException: boom"),
	),
	exact(
		"error string level0",
		"error('boom', 0)",
		Second::Text("boom"),
		"0at error",
		Some("se.krka.kahlua.vm.KahluaException: boom"),
	),
	exact(
		"error string level2",
		"error('boom', 2)",
		Second::Text("boom"),
		"2at error",
		Some("se.krka.kahlua.vm.KahluaException: boom"),
	),
	exact("error table", "error({})", Second::Table, "at error", None),
	exact(
		"error number",
		"error(42)",
		Second::Number(42.0),
		"at error",
		Some("se.krka.kahlua.vm.KahluaException: 42.0"),
	),
	exact(
		"error nil",
		"error(nil)",
		Second::Nil,
		"at error",
		Some("se.krka.kahlua.vm.KahluaException: nil"),
	),
	exact(
		"error boolean",
		"error(false)",
		Second::Boolean(false),
		"at error",
		Some("se.krka.kahlua.vm.KahluaException: false"),
	),
	exact(
		"error java value",
		"error(ArrayList.new())",
		Second::Userdata,
		"at error",
		None,
	),
	exact(
		"error function",
		"error(print)",
		Second::Function,
		"at error",
		Some("se.krka.kahlua.vm.KahluaException: print"),
	),
	exact(
		"assert false",
		"assert(false)",
		Second::Text("assertion failed"),
		"at error",
		Some("se.krka.kahlua.vm.KahluaException: assertion failed"),
	),
	exact(
		"assert message",
		"assert(false, 'amsg')",
		Second::Text("amsg"),
		"at error",
		Some("se.krka.kahlua.vm.KahluaException: amsg"),
	),
	exact(
		"assert table",
		"assert(false, {})",
		Second::Table,
		"at error",
		None,
	),
	exact(
		"error in metamethod",
		"return setmetatable({}, {__add = function() error('inmeta') end}) + 1",
		Second::Text("inmeta"),
		"at error",
		Some("se.krka.kahlua.vm.KahluaException: inmeta"),
	),
	exact(
		"run loaded chunk error",
		"return loadstring(\"error('inchunk')\")()",
		Second::Text("inchunk"),
		"at error",
		Some("se.krka.kahlua.vm.KahluaException: inchunk"),
	),
	exact(
		"constructor exception",
		"return ArrayList.new(-1)",
		Second::Text(
			"java.lang.IllegalArgumentException: Illegal Capacity: -1 java.lang.RuntimeException",
		),
		"at new",
		Some(
			"java.lang.RuntimeException: java.lang.IllegalArgumentException: Illegal Capacity: -1",
		),
	),
	exact(
		"bridge wrong count",
		"return ArrayList.new():get()",
		Second::Text("expected 1 argument, got 0 java.lang.RuntimeException"),
		"at get",
		Some("java.lang.RuntimeException: expected 1 argument, got 0"),
	),
	exact(
		"bridge wrong self",
		"return ArrayList.new().size()",
		Second::Text(
			"size: Expected a method call but got a function call. Correct syntax: int obj:size()\n java.lang.RuntimeException",
		),
		"at size",
		Some(
			"java.lang.RuntimeException: size: Expected a method call but got a function call. Correct syntax: int obj:size()\n",
		),
	),
	exact(
		"bridge conversion single",
		"return ArrayList.new():get('1')",
		Second::Text("expected argument of type int, got String java.lang.RuntimeException"),
		"at get",
		Some("java.lang.RuntimeException: expected argument of type int, got String"),
	),
];

/// Pieces of one failed `pcall`, read back from the VM.
struct Failure {
	count: f64,
	ok: Value,
	second: Value,
	trace: String,
	exception_type: String,
	exception_text: String,
}

/// Line of the chunk that holds the probe call (the traceback names it).
const PROBE_LINE: u32 = 3;

/// Runs `body` the way the recorded probe does: as a function written in the argument list of a call that also
/// passes a text label, under `pcall`. The original names such a function by its label.
fn failure_labelled(lua: &Lua, label: &str, body: &str) -> Failure {
	let chunk = format!(
		"local function pack(...) return select('#', ...), ... end\n\
		 local function P(label, fn) return pack(pcall(fn)) end\n\
		 local count, ok, second, trace, exception = P(\"{label}\", function() {body} end)\n\
		 return count, ok, second, trace, type(exception), tostring(exception)"
	);
	let out = lua
		.eval(&chunk, "=probe")
		.unwrap_or_else(|e| panic!("{body}: {e}"));
	failure_from(out)
}

fn failure_of(lua: &Lua, body: &str) -> Failure {
	failure_labelled(lua, "case", body)
}

fn failure_from(out: Vec<Value>) -> Failure {
	Failure {
		count: out[0].as_number().unwrap(),
		ok: out[1].clone(),
		second: out[2].clone(),
		trace: out[3].as_text().unwrap_or_default(),
		exception_type: out[4].as_text().unwrap(),
		exception_text: out[5].as_text().unwrap(),
	}
}

fn check_second(case: &Case, second: &Value) {
	match case.second {
		Second::Text(text) => assert_eq!(second.as_text().as_deref(), Some(text), "{}", case.name),
		Second::Number(n) => assert_eq!(second.as_number(), Some(n), "{}", case.name),
		Second::Boolean(b) => assert_eq!(second.as_bool(), Some(b), "{}", case.name),
		Second::Nil => assert!(second.is_nil(), "{}", case.name),
		Second::Table => assert!(matches!(second, Value::Table(_)), "{}", case.name),
		Second::Function => assert!(matches!(second, Value::Function(_)), "{}", case.name),
		Second::Userdata => assert!(
			matches!(second, Value::Object(_) | Value::Other(_)),
			"{}",
			case.name
		),
	}
}

/// Every line is `at <name>` or `at <name>:<line>` and ends in a line break; the first line is `first`.
fn check_trace_shape(name: &str, trace: &str, first: &str) {
	let without_level = trace.trim_start_matches(|c: char| c.is_ascii_digit());
	for line in without_level.split_inclusive('\n') {
		assert!(
			line.starts_with("at ") && line.ends_with('\n'),
			"{name}: bad traceback line {line:?} in {trace:?}"
		);
	}
	if !first.is_empty() {
		assert_eq!(trace.lines().next(), Some(first), "{name}: {trace:?}");
	}
}

fn check_failure_shape(case: &Case, failure: &Failure) {
	assert_eq!(failure.count, 4.0, "{}", case.name);
	assert_eq!(failure.ok.as_bool(), Some(false), "{}", case.name);
	assert_eq!(failure.exception_type, "userdata", "{}", case.name);
	assert!(!failure.trace.is_empty(), "{}", case.name);
	check_trace_shape(case.name, &failure.trace, case.trace_first);
}

#[test]
fn a_failed_pcall_returns_four_values_in_every_jit_mode() {
	for lua in modes() {
		for case in CASES {
			let failure = failure_of(&lua, case.body);
			check_failure_shape(case, &failure);
			check_second(case, &failure.second);
			if let Some(text) = case.exception {
				assert_eq!(failure.exception_text, text, "{}", case.name);
			}
		}
	}
}

/// A failure raised by the VM or a library function, as the recorded probe (b14, e01) shows it: the text, the class
/// the original throws for it, and the first traceback line (`None` where the original's function is written in Lua,
/// so the first line names a Lua function this VM does not have).
struct VmCase {
	label: &'static str,
	body: &'static str,
	message: &'static str,
	class: &'static str,
	first_line: Option<&'static str>,
}

const CAST: &str = "java.lang.ClassCastException";
const NULL_POINTER: &str = "java.lang.NullPointerException";

const fn labelled(label: &'static str, body: &'static str, message: &'static str) -> VmCase {
	VmCase {
		label,
		body,
		message,
		class: RUNTIME,
		first_line: Some("LABEL"),
	}
}

const fn native(
	label: &'static str,
	body: &'static str,
	message: &'static str,
	function: &'static str,
) -> VmCase {
	VmCase {
		label,
		body,
		message,
		class: RUNTIME,
		first_line: Some(function),
	}
}

const VM_CASES: &[VmCase] = &[
	labelled(
		"index nil local",
		"local t = nil; return t.x",
		"attempted index: x of non-table: null",
	),
	labelled(
		"index nil field chain",
		"local t = {}; return t.a.b",
		"attempted index: b of non-table: null",
	),
	labelled(
		"call nil local",
		"local f = nil; f()",
		"Object tried to call nil in call nil local",
	),
	labelled(
		"call undefined global",
		"undefined_fn_xyz()",
		"Object tried to call nil in call undefined global",
	),
	labelled(
		"arith nil",
		"local a; return a + 1",
		"__add not defined for operands in arith nil",
	),
	labelled(
		"arith string",
		"return 'a' + 1",
		"__add not defined for operands in arith string",
	),
	labelled(
		"compare nil number",
		"return nil < 1",
		"__lt not defined for operand",
	),
	labelled(
		"compare table table",
		"return {} < {}",
		"__lt not defined for operand",
	),
	labelled(
		"concat nil",
		"return 'a' .. nil",
		"__concat not defined for operands: a and null",
	),
	labelled(
		"length of number",
		"return #5",
		"__len not defined for operand",
	),
	labelled(
		"setfield on nil",
		"local t; t.x = 1",
		"attempted index of non-table",
	),
	labelled(
		"setfield on number",
		"local n = 5; n.x = 1",
		"attempted index of non-table",
	),
	native(
		"string.format bad",
		"return string.format('%d', 'x')",
		"bad argument #2 to 'format' (double expected, got nil)",
		"at format",
	),
	native(
		"tostring none",
		"return tostring()",
		"Not enough arguments",
		"at tostring",
	),
	native(
		"tonumber bad base",
		"return tonumber('1', 99)",
		"base out of range",
		"at tonumber",
	),
	native(
		"setmetatable bad",
		"setmetatable(1, {})",
		"Could not set metatable for object",
		"at setmetatable",
	),
	labelled(
		"bridge missing method",
		"return ArrayList.new():nosuch()",
		"",
	),
	labelled(
		"bridge operator",
		"return ArrayList.new() + 1",
		"__add not defined for operands in bridge operator",
	),
	labelled(
		"bridge index nil of java",
		"return ArrayList.new():get(0).x.y",
		"attempted index: y of non-table: null",
	),
	VmCase {
		label: "string.rep bad arg",
		body: "return string.rep()",
		message: "Cannot invoke \"java.lang.Double.doubleValue()\" because \"o\" is null",
		class: NULL_POINTER,
		first_line: None,
	},
	VmCase {
		label: "tail call of nil",
		body: "return undefined_fn_xyz()",
		message: "",
		class: RUNTIME,
		first_line: Some("LABEL"),
	},
	VmCase {
		label: "for string bound",
		body: "for i = 1, 'b' do end",
		message: "class java.lang.String cannot be cast to class java.lang.Double (java.lang.String and java.lang.Double are in module java.base of loader 'bootstrap')",
		class: CAST,
		first_line: Some("LABEL"),
	},
	VmCase {
		label: "for nil bound",
		body: "for i = 1, nil do end",
		message: "Cannot invoke \"java.lang.Double.doubleValue()\" because \"o\" is null",
		class: NULL_POINTER,
		first_line: Some("LABEL"),
	},
];

#[test]
fn errors_raised_by_the_vm_read_as_the_originals_do_in_every_jit_mode() {
	for lua in modes() {
		for case in VM_CASES {
			let failure = failure_labelled(&lua, case.label, case.body);
			assert_eq!(failure.count, 4.0, "{}", case.label);
			let expected = format!("{} {}", case.message, case.class);
			assert_eq!(
				failure.second.as_text().as_deref(),
				Some(expected.as_str()),
				"{}",
				case.label
			);
			assert_eq!(
				failure.exception_text,
				format!("{}: {}", case.class, case.message),
				"{}",
				case.label
			);
			let Some(first) = case.first_line else {
				continue;
			};
			let first = if first == "LABEL" {
				format!("at {}:{PROBE_LINE}", case.label)
			} else {
				first.to_string()
			};
			assert_eq!(
				failure.trace.lines().next(),
				Some(first.as_str()),
				"{}",
				case.label
			);
		}
	}
}

#[test]
fn a_function_is_named_by_the_text_label_or_local_before_it() {
	let lua = vm(true, false);
	let out = run(
		&lua,
		"local function own() local info = debug.getinfo(2, 'n') return info.gamename end
		 local function show(label, fn) return (fn()) end
		 local function with_local() local up = 0; return (function() return (own()) end)() end
		 local function declared() return (own()) end
		 local nested = {}
		 function nested.field() return (own()) end
		 return show('label', function() return (own()) end),
		        with_local(), declared(), nested.field(),
		        setmetatable({}, { __index = function() return (own()) end }).x",
	);
	let text = |i: usize| out[i].as_text();
	assert_eq!(text(0).as_deref(), Some("label"));
	assert_eq!(text(1).as_deref(), Some("up"));
	assert_eq!(text(2).as_deref(), Some("declared"));
	assert_eq!(text(3).as_deref(), Some("field"));
	assert!(out[4].is_nil(), "a metamethod function has no name");
}

#[test]
fn error_and_assert_raise_script_exceptions_and_the_rest_runtime_exceptions() {
	let lua = vm(true, false);
	let script = failure_of(&lua, "error('x')");
	assert!(script.exception_text.starts_with(&format!("{SCRIPT}: ")));
	let runtime = failure_of(&lua, "local t = nil; return t.x");
	assert!(runtime.exception_text.starts_with(&format!("{RUNTIME}: ")));
}

#[test]
fn a_pcall_aimed_at_a_non_function_has_an_empty_traceback() {
	for lua in modes() {
		for (call, message) in [
			("pcall(nil)", "tried to call nil"),
			("pcall(5)", "tried to call a non-function"),
			("pcall({})", "tried to call a non-function"),
			("pcall('s')", "tried to call a non-function"),
		] {
			let out = run(
				&lua,
				&format!("local a, b, c, d = {call} return a, b, c, tostring(d)"),
			);
			assert_eq!(out[0].as_bool(), Some(false), "{call}");
			assert_eq!(
				out[1].as_text().as_deref(),
				Some(format!("{message}{ERROR_SUFFIX}").as_str()),
				"{call}"
			);
			assert_eq!(out[2].as_text().as_deref(), Some(""), "{call}");
			assert_eq!(
				out[3].as_text().as_deref(),
				Some(format!("{RUNTIME}: {message}").as_str()),
				"{call}"
			);
		}
	}
}

#[test]
fn a_pcall_aimed_straight_at_an_engine_function_names_it() {
	for lua in modes() {
		let out = run(
			&lua,
			"local l = ArrayList.new()
			 local a, b, c, d = pcall(error, 'direct')
			 local e, f, g, h = pcall(l.get, l, '1')
			 local i, j, k, m = pcall(error, {})
			 return b, c, tostring(d), f, g, tostring(h), (j:gsub('0x%x+', 'ADDR'))",
		);
		let text = |i: usize| out[i].as_text().unwrap();
		assert_eq!(text(0), format!("{SCRIPT} direct in error{ERROR_SUFFIX}"));
		assert_eq!(text(1), "at error\n");
		assert_eq!(text(2), format!("{RUNTIME}: {SCRIPT} direct in error"));
		let bridge = "java.lang.RuntimeException expected argument of type int, got String in get";
		assert_eq!(text(3), format!("{bridge}{ERROR_SUFFIX}"));
		assert_eq!(text(4), "at get\n");
		assert_eq!(text(5), format!("{RUNTIME}: {bridge}"));
		assert_eq!(
			text(6),
			format!("{SCRIPT} table ADDR in error{ERROR_SUFFIX}")
		);
	}
}

#[test]
fn a_successful_pcall_returns_true_and_all_results() {
	for lua in modes() {
		let out = run(
			&lua,
			"local function count(...) return select('#', ...) end
			 return count(pcall(function() end)),
			        count(pcall(function() return 1, 2, 3 end)),
			        count(pcall(function() return nil end)),
			        select(2, pcall(function(a, b) return a .. b end, 'x', 'y'))",
		);
		let numbers: Vec<_> = out.iter().map(Value::as_number).collect();
		assert_eq!(numbers[..3], [Some(1.0), Some(4.0), Some(2.0)]);
		assert_eq!(out[3].as_text().as_deref(), Some("xy"));
	}
}

#[test]
fn error_without_an_argument_raises_nothing() {
	for lua in modes() {
		let out = run(&lua, "return select('#', pcall(error)), (pcall(error))");
		assert_eq!(out[0].as_number(), Some(1.0));
		assert_eq!(out[1].as_bool(), Some(true));
	}
}

#[test]
fn nested_pcalls_return_their_own_four_values() {
	for lua in modes() {
		let out = run(
			&lua,
			"local function inner() error('inner') end
			 local function outer() return 4, pcall(inner) end
			 local results = { pcall(outer) }
			 return #results, results[2], results[3], results[4],
			        select(2, pcall(function() local _, e = pcall(inner) error(e, 0) end))",
		);
		assert_eq!(out[0].as_number(), Some(6.0));
		assert_eq!(out[1].as_number(), Some(4.0));
		assert_eq!(out[2].as_bool(), Some(false));
		assert_eq!(out[3].as_text().as_deref(), Some("inner"));
		assert_eq!(out[4].as_text().as_deref(), Some("inner"));
	}
}

#[test]
fn rethrowing_the_exception_object_nests_its_text() {
	for lua in modes() {
		let out = run(
			&lua,
			"local _, _, _, exception = pcall(function() return ArrayList.new():get('1') end)
			 local ok, value, _, outer = pcall(function() error(exception, 0) end)
			 return rawequal(value, exception), tostring(outer)",
		);
		assert_eq!(out[0].as_bool(), Some(true));
		assert_eq!(
			out[1].as_text().as_deref(),
			Some(
				format!("{SCRIPT}: {RUNTIME}: expected argument of type int, got String").as_str()
			)
		);
	}
}

#[test]
fn an_exception_object_is_an_exception_with_no_methods() {
	for lua in modes() {
		let out = run(
			&lua,
			"local _, _, _, e = pcall(function() return ArrayList.new():get() end)
			 return type(e), instanceof(e, 'Exception'), instanceof(e, 'RuntimeException'),
			        instanceof({}, 'Exception'), (pcall(function() return e:getMessage() end)),
			        (pcall(function() return e:getClass() end))",
		);
		assert_eq!(out[0].as_text().as_deref(), Some("userdata"));
		assert_eq!(out[1].as_bool(), Some(true));
		assert_eq!(out[2].as_bool(), Some(false));
		assert_eq!(out[3].as_bool(), Some(false));
		assert_eq!(out[4].as_bool(), Some(false));
		assert_eq!(out[5].as_bool(), Some(false));
	}
}

#[test]
fn a_failed_resume_returns_three_values() {
	for lua in modes() {
		let out = run(&lua, include_str!("../lua/tests/failed_resume.lua"));
		let internal = "Internal Kahlua error - coroutine changed in pcall";
		assert_eq!(
			out[0].as_number(),
			Some(4.0),
			"create refuses the native function error"
		);
		assert_eq!(out[1].as_text().as_deref(), Some(internal));
		assert!(out[2].as_text().unwrap().starts_with("at error\nat "));
		assert_eq!(
			out[3].as_text().as_deref(),
			Some("attempted index: x of non-table: null")
		);
		assert!(out[4].as_text().unwrap().starts_with("at "));
		assert_eq!(out[5].as_text().as_deref(), Some(internal));
		assert!(out[6].as_text().unwrap().starts_with("at get\n"));
	}
}

#[test]
fn coroutines_that_succeed_resume_and_yield_as_before() {
	for lua in modes() {
		let out = run(
			&lua,
			"local co = coroutine.create(function(a) local b = coroutine.yield(a + 1) return b * 2 end)
			 local _, first = coroutine.resume(co, 1)
			 local _, second = coroutine.resume(co, 5)
			 return first, second, coroutine.status(co)",
		);
		assert_eq!(out[0].as_number(), Some(2.0));
		assert_eq!(out[1].as_number(), Some(10.0));
		assert_eq!(out[2].as_text().as_deref(), Some("dead"));
	}
}

#[test]
fn engine_functions_work_inside_a_coroutine() {
	for lua in modes() {
		let out = run(
			&lua,
			"local co = coroutine.wrap(function(l) coroutine.yield(l:size()) local first = l:get(0) return first end)
			 local l = ArrayList.new()
			 return co(l), co()",
		);
		assert_eq!(out[0].as_number(), Some(1.0));
		assert_eq!(out[1].as_text().as_deref(), Some("a"));
	}
}

#[test]
fn pcall_in_a_hot_loop_keeps_its_results_with_the_jit_on() {
	for lua in modes() {
		let out = run(
			&lua,
			"local ok_count, failed_count = 0, 0
			 for i = 1, 3000 do
			   local ok, value, trace, exception = pcall(function(n) if n % 3 == 0 then error('bad ' .. n) end return n end, i)
			   if ok then ok_count = ok_count + 1 else failed_count = failed_count + 1 end
			 end
			 return ok_count, failed_count",
		);
		assert_eq!(out[0].as_number(), Some(2000.0));
		assert_eq!(out[1].as_number(), Some(1000.0));
	}
}

/// Cost of a successful `pcall` with the JIT on (run with `--ignored --nocapture` in release mode). The reference
/// rows are `xpcall` with an empty handler (what the stock `pcall` costs) and a pcall written as a Rust function.
#[test]
#[ignore = "timing, run by hand"]
fn measure_successful_pcall_cost() {
	for jit in [true, false] {
		println!("JIT {}", if jit { "on" } else { "off" });
		measure_with(&vm(jit, false));
	}
}

/// The text in `pcall_cost.lua` that stands for the call being timed.
const CALL_PLACEHOLDER: &str = "CALL";

fn measure_with(lua: &Lua) {
	let native = lua.create_function(|_, args| {
		let mut args = args.into_iter();
		let Some(Value::Function(f)) = args.next() else {
			return Ok(vec![Value::Bool(false)]);
		};
		let rest: Vec<Value> = args.collect();
		let mut out = vec![Value::Bool(true)];
		out.extend(f.call(&rest)?);
		Ok(out)
	});
	lua.globals()
		.set_str("native_pcall", &Value::Function(native))
		.unwrap();
	let source =
		|call: &str| include_str!("../lua/tests/pcall_cost.lua").replace(CALL_PLACEHOLDER, call);
	for (label, call) in [
		("pcall (rules)", "pcall(f, i)"),
		(
			"xpcall with handler (stock pcall cost)",
			"xpcall(f, handler, i)",
		),
		("native pcall (Rust function)", "native_pcall(f, i)"),
	] {
		let ms = lua.eval(&source(call), "=bench").unwrap()[0]
			.as_number()
			.unwrap();
		println!("{label}: {ms:.1} ms per 1e6 calls");
	}
	let failing = lua
		.eval(
			"local start = os.clock()
			 for i = 1, 100000 do pcall(error, 'x') end
			 local direct = os.clock() - start
			 start = os.clock()
			 local function fails() error('x') end
			 for i = 1, 100000 do pcall(fails) end
			 return direct * 1000, (os.clock() - start) * 1000",
			"=bench",
		)
		.unwrap();
	println!(
		"failing pcall: {:.1} ms per 1e5 aimed at error, {:.1} ms per 1e5 through a Lua function",
		failing[0].as_number().unwrap(),
		failing[1].as_number().unwrap()
	);
}

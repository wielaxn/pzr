//! The bridge rules of spec/lua-bridge/lua-java-bridge.md on stand-in classes (an `ArrayList`, `Integer`, `Math`,
//! `Vector2`). Expected texts and values are the oracle's (the spec's measured examples, `.local/golden/bridge/`).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use pz_lua::{
	Arg, ClassDef, Constant, ERROR_SUFFIX, Exception, HandleBits, LogKind, Lua, LuaOptions,
	MethodDef, Overload, ParamType, Return, Value,
};

const LIST_KIND: u8 = 200;

type Lists = Rc<RefCell<HashMap<u64, Vec<Return>>>>;

fn list_bits(call: &pz_lua::Call<'_>) -> HandleBits {
	call.this.expect("instance call")
}

fn element(arg: &Arg) -> Return {
	match arg {
		Arg::Value(Value::Number(n)) => Return::Double(*n),
		Arg::Value(Value::Str(bytes)) => Return::Text(String::from_utf8_lossy(bytes).into_owned()),
		Arg::Text(text) => Return::Text(text.clone()),
		_ => Return::Null,
	}
}

fn array_list(lists: &Lists, next_id: &Rc<Cell<u64>>) -> ClassDef {
	let mut class = ClassDef::new("ArrayList", "java.util.ArrayList");
	let make = |lists: &Lists, next_id: &Rc<Cell<u64>>| {
		let id = next_id.get();
		next_id.set(id + 1);
		lists.borrow_mut().insert(id, Vec::new());
		Return::Object {
			bits: HandleBits {
				raw: id,
				kind: LIST_KIND,
			},
			class: "ArrayList".into(),
		}
	};
	let (l, n) = (lists.clone(), next_id.clone());
	let (l2, n2) = (lists.clone(), next_id.clone());
	class
		.constructors
		.push(Overload::new(&[], "void", move |_| Ok(make(&l, &n))));
	class
		.constructors
		.push(Overload::new(&[ParamType::Int], "void", move |call| {
			if call.int(0) < 0 {
				return Err(Exception(format!(
					"java.lang.IllegalArgumentException: Illegal Capacity: {}",
					call.int(0)
				)));
			}
			Ok(make(&l2, &n2))
		}));
	let l = lists.clone();
	class.methods.push(MethodDef::single(
		"size",
		Overload::new(&[], "int", move |call| {
			Ok(Return::Int(l.borrow()[&list_bits(call).raw].len() as i64))
		}),
	));
	let l = lists.clone();
	class.methods.push(MethodDef::single(
		"get",
		Overload::new(&[ParamType::Int], "E", move |call| {
			let lists = l.borrow();
			let list = &lists[&list_bits(call).raw];
			list.get(call.int(0) as usize).cloned().ok_or_else(|| {
				Exception(format!(
					"IndexOutOfBoundsException: Index {} out of bounds",
					call.int(0)
				))
			})
		}),
	));
	let (add_one, add_at) = (lists.clone(), lists.clone());
	class.methods.push(MethodDef {
		name: "add".into(),
		overloads: vec![
			Overload::new(&[ParamType::Object], "boolean", move |call| {
				add_one
					.borrow_mut()
					.get_mut(&list_bits(call).raw)
					.unwrap()
					.push(element(&call.args[0]));
				Ok(Return::Bool(true))
			}),
			Overload::new(&[ParamType::Int, ParamType::Object], "void", move |call| {
				let at = call.int(0) as usize;
				let mut lists = add_at.borrow_mut();
				let list = lists.get_mut(&list_bits(call).raw).unwrap();
				if at > list.len() {
					return Err(Exception("IndexOutOfBoundsException".into()));
				}
				list.insert(at, element(&call.args[1]));
				Ok(Return::Void)
			}),
		],
	});
	class.methods.push(MethodDef::single(
		"toArray",
		Overload::new(&[], "Object[]", {
			let l = lists.clone();
			move |call| Ok(Return::Array(l.borrow()[&list_bits(call).raw].clone()))
		}),
	));
	class.methods.push(MethodDef::single(
		"sum",
		Overload::new(
			&[ParamType::Array(Box::new(ParamType::Double))],
			"double",
			|call| {
				let Arg::Array(items) = &call.args[0] else {
					return Err(Exception("no array".into()));
				};
				Ok(Return::Double(
					items
						.iter()
						.map(|a| if let Arg::Float(n) = a { *n } else { 0.0 })
						.sum(),
				))
			},
		),
	));
	class
}

type Log = Rc<RefCell<Vec<(LogKind, String)>>>;

fn setup() -> (Lua, Lists, Log) {
	let lua = Lua::new(LuaOptions::default()).unwrap();
	let lists: Lists = Rc::default();
	let next_id = Rc::new(Cell::new(1u64));
	let log = Rc::new(RefCell::new(Vec::new()));
	let sink = log.clone();
	lua.set_logger(move |entry| sink.borrow_mut().push((entry.kind, entry.message.clone())));
	lua.register_class(array_list(&lists, &next_id)).unwrap();
	let mut stack = ClassDef::new("Stack", "java.util.Stack");
	stack.parent = Some("ArrayList".into());
	stack.constructors.push(Overload::new(&[], "void", {
		let (l, n) = (lists.clone(), next_id.clone());
		move |_| {
			let id = n.get();
			n.set(id + 1);
			l.borrow_mut().insert(id, Vec::new());
			Ok(Return::Object {
				bits: HandleBits {
					raw: id,
					kind: LIST_KIND,
				},
				class: "Stack".into(),
			})
		}
	}));
	lua.register_class(stack).unwrap();

	let mut integer = ClassDef::new("Integer", "java.lang.Integer");
	integer.statics.push(MethodDef::single(
		"toString",
		Overload::new(&[ParamType::Int], "String", |call| {
			Ok(Return::Text(call.int(0).to_string()))
		}),
	));
	integer
		.constants
		.push(("SIZE".into(), Constant::Number(32.0)));
	lua.register_class(integer).unwrap();
	let mut float = ClassDef::new("Float", "java.lang.Float");
	float.statics.push(MethodDef::single(
		"tenth",
		Overload::new(&[], "float", |_| Ok(Return::Float(0.1))),
	));
	float.statics.push(MethodDef::single(
		"toString",
		Overload::new(&[ParamType::Float], "String", |call| {
			Ok(Return::Text(format!("{}", call.float(0) as f32)))
		}),
	));
	float.statics.push(MethodDef::single(
		"big",
		Overload::new(&[], "long", |_| Ok(Return::Int(9_007_199_254_740_993))),
	));
	lua.register_class(float).unwrap();
	let mut math = ClassDef::new("Math", "java.lang.Math");
	math.statics.push(MethodDef {
		name: "abs".into(),
		overloads: vec![
			Overload::new(&[ParamType::Int], "int", |call| {
				Ok(Return::Int(call.int(0).abs()))
			}),
			Overload::new(&[ParamType::Double], "double", |call| {
				Ok(Return::Double(call.float(0).abs()))
			}),
		],
	});
	math.statics.push(MethodDef::single(
		"random",
		Overload::new(&[], "double", |_| Ok(Return::Double(0.25))),
	));
	lua.register_class(math).unwrap();
	lua.register_global_function(MethodDef::single(
		"isServer",
		Overload::new(&[], "boolean", |_| Ok(Return::Bool(false))),
	))
	.unwrap();
	(lua, lists, log)
}

fn run(lua: &Lua, code: &str) -> Vec<Value> {
	lua.eval(code, "=t")
		.unwrap_or_else(|e| panic!("{code}: {e}"))
}

fn error_text(lua: &Lua, code: &str) -> String {
	lua.exec(code, "=t").expect_err(code).message().to_string()
}

#[test]
fn instance_calls_and_return_values() {
	let (lua, _, _) = setup();
	let out = run(
		&lua,
		"local al = ArrayList.new() al:add('a') al:add(5) return al:size(), al:get(0), al:get(1)",
	);
	assert_eq!(out[0].as_number(), Some(2.0));
	assert_eq!(out[1].as_text().as_deref(), Some("a"));
	// V7: a number given to an Object parameter stays a double.
	assert_eq!(out[2].as_number(), Some(5.0));
}

#[test]
fn argument_count_is_checked_exactly() {
	let (lua, _, _) = setup();
	let expect = |code: &str, text: &str| {
		assert_eq!(
			error_text(&lua, &format!("local al = ArrayList.new() {code}")),
			format!("{text}{ERROR_SUFFIX}")
		);
	};
	expect("al:get()", "expected 1 argument, got 0");
	expect("al:get(0, 1)", "expected 1 argument, got 2");
	expect("al:size(1)", "expected 0 arguments, got 1");
	expect("al:size(nil)", "expected 0 arguments, got 1");
}

#[test]
fn a_wrong_type_for_a_single_signature_names_both_types() {
	let (lua, _, _) = setup();
	let expect = |arg: &str, got: &str| {
		let code = format!("local al = ArrayList.new() al:get({arg})");
		assert_eq!(
			error_text(&lua, &code),
			format!("expected argument of type int, got {got}{ERROR_SUFFIX}")
		);
	};
	expect("'1'", "String");
	expect("true", "Boolean");
	expect("{}", "KahluaTableImpl");
	expect("function() end", "LuaClosure");
	expect("ArrayList.new()", "ArrayList");
}

#[test]
fn numbers_are_cut_toward_zero_and_saturate() {
	let (lua, _, _) = setup();
	let out = run(
		&lua,
		"return Integer.toString(255.9), Integer.toString(-1.5), Integer.toString(2^31), \
		 Integer.toString(-2^31 - 1), Integer.toString(0/0)",
	);
	let texts: Vec<_> = out.iter().map(|v| v.as_text().unwrap()).collect();
	assert_eq!(texts, ["255", "-1", "2147483647", "-2147483648", "0"]);
}

#[test]
fn a_number_never_becomes_text_and_text_never_a_number() {
	let (lua, _, _) = setup();
	assert!(
		error_text(&lua, "Integer.toString('5')")
			.starts_with("expected argument of type int, got String")
	);
	let out = run(
		&lua,
		"local ok = pcall(function() return Integer.toString(true) end) return ok",
	);
	assert_eq!(out[0].as_bool(), Some(false));
}

#[test]
fn floats_widen_exactly_and_big_integers_round() {
	let (lua, _, _) = setup();
	let out = run(&lua, "return Float.tenth(), Float.big()");
	assert_eq!(out[0].as_number(), Some(0.10000000149011612));
	assert_eq!(out[1].as_number(), Some(9007199254740992.0));
}

#[test]
fn overloads_pick_by_pass_and_report_no_implementation() {
	let (lua, _, _) = setup();
	// Two signatures of one name: (Object) and (int, Object).
	let out = run(
		&lua,
		"local al = ArrayList.new() local r = al:add(1) al:add(0, 'z') return r, al:size(), al:get(0)",
	);
	assert_eq!(out[0].as_bool(), Some(true));
	assert_eq!(out[1].as_number(), Some(2.0));
	assert_eq!(out[2].as_text().as_deref(), Some("z"));
	// O4: the message prints each argument with its class, self first.
	let message = error_text(&lua, "local al = ArrayList.new() al:add('x', 1)");
	assert_eq!(
		message,
		format!(
			"No implementation found for function: add(class java.util.ArrayList java.util.ArrayList@2, \
			 class java.lang.String x, class java.lang.Double 1.0)){ERROR_SUFFIX}"
		)
	);
	assert!(
		error_text(&lua, "Math.abs('-5')")
			.starts_with("No implementation found for function: abs(class java.lang.String -5))")
	);
	// A number reaches the int signature by pass 2 (O2), and the double one for a fraction: the int-only
	// signature is tried after others of the same length, and an exact double match is not required (O5).
	assert_eq!(run(&lua, "return Math.abs(-5)")[0].as_number(), Some(5.0));
}

#[test]
fn the_constructor_and_zero_parameter_rules() {
	let (lua, _, _) = setup();
	// C5: a parameterless static function ignores one argument, and not two.
	assert_eq!(
		run(&lua, "return Math.random(5)")[0].as_number(),
		Some(0.25)
	);
	assert!(error_text(&lua, "Math.random(5, 6)").starts_with("expected 0 arguments, got 2"));
	assert_eq!(run(&lua, "return isServer(1)")[0].as_bool(), Some(false));
	// E4: an exception inside a constructor is a Lua error.
	let message = error_text(&lua, "ArrayList.new(-1)");
	assert_eq!(
		message,
		format!("java.lang.IllegalArgumentException: Illegal Capacity: -1{ERROR_SUFFIX}")
	);
}

#[test]
fn an_exception_in_a_method_returns_no_values_and_is_logged() {
	let (lua, _, log) = setup();
	let out = run(
		&lua,
		"local al = ArrayList.new() local n = select('#', al:get(99)) local x = al:get(99) return n, x",
	);
	assert_eq!(out[0].as_number(), Some(0.0));
	assert!(out[1].is_nil());
	let log = log.borrow();
	assert_eq!(log.len(), 2);
	assert!(
		log.iter()
			.all(|(kind, text)| *kind == LogKind::Exception && text.contains("IndexOutOfBounds"))
	);
}

#[test]
fn rejected_calls_are_logged_even_inside_pcall() {
	let (lua, _, log) = setup();
	let out = run(&lua, "local al = ArrayList.new() return pcall(al.get, al)");
	assert_eq!(out[0].as_bool(), Some(false));
	assert_eq!(
		out[1].as_text().unwrap(),
		// A pcall aimed straight at the engine function names it (spec E9, "When pcall's target is a Java function").
		format!("java.lang.RuntimeException expected 1 argument, got 0 in get{ERROR_SUFFIX}")
	);
	assert_eq!(log.borrow().len(), 1);
	assert_eq!(log.borrow()[0].0, LogKind::BridgeError);
}

#[test]
fn nil_is_null_for_references_and_an_engine_failure_for_primitives() {
	let (lua, _, _) = setup();
	let out = run(
		&lua,
		"local al = ArrayList.new() al:add(nil) return al:size(), select('#', al:get(nil))",
	);
	assert_eq!(out[0].as_number(), Some(1.0));
	assert_eq!(out[1].as_number(), Some(0.0));
}

#[test]
fn a_function_is_not_converted_and_a_table_becomes_an_array() {
	let (lua, _, _) = setup();
	let out = run(
		&lua,
		"local al = ArrayList.new() return al:sum({1, 2, 3.5})",
	);
	assert_eq!(out[0].as_number(), Some(6.5));
	assert!(
		error_text(&lua, "ArrayList.new():sum({1, 'x'})")
			.starts_with("expected argument of type double[], got KahluaTableImpl")
	);
	assert!(
		error_text(&lua, "ArrayList.new():sum(function() end)")
			.starts_with("expected argument of type double[], got LuaClosure")
	);
}

#[test]
fn arrays_come_back_as_new_plain_tables() {
	let (lua, _, _) = setup();
	let out = run(
		&lua,
		"local al = ArrayList.new() al:add('a') al:add('b') local t = al:toArray() \
		 return #t, t[2], getmetatable(t) == nil, al:toArray() == t",
	);
	assert_eq!(out[0].as_number(), Some(2.0));
	assert_eq!(out[1].as_text().as_deref(), Some("b"));
	assert_eq!(out[2].as_bool(), Some(true));
	assert_eq!(out[3].as_bool(), Some(false));
}

#[test]
fn method_help_is_shown_for_a_function_call_of_a_method() {
	let (lua, _, _) = setup();
	assert_eq!(
		error_text(&lua, "local al = ArrayList.new() local f = al.get f(0)"),
		format!(
			"get: Expected a method call but got a function call. Correct syntax: E obj:get(int arg1)\n{ERROR_SUFFIX}"
		)
	);
}

#[test]
fn class_tables_are_hookable_and_per_class() {
	let (lua, _, _) = setup();
	let out = run(&lua, include_str!("../lua/tests/class_table_hooks.lua"));
	assert_eq!(out[0].as_number(), Some(100.0));
	// The hook is not inherited by the subclass table.
	assert_eq!(out[1].as_number(), Some(0.0));
	assert_eq!(out[2].as_number(), Some(0.0));
	assert_eq!(out[3].as_bool(), Some(true));
	assert_eq!(out[4].as_bool(), Some(true));
}

#[test]
fn a_new_name_in_the_index_table_is_callable_and_removal_makes_it_fail() {
	let (lua, _, _) = setup();
	let out = run(
		&lua,
		"local al = ArrayList.new() local m = __classmetatables[ArrayList.class].__index \
		 m.twice = function(self) return self:size() * 2 end al:add(1) local r = al:twice() \
		 m.twice = nil return r, pcall(function() return al:twice() end)",
	);
	assert_eq!(out[0].as_number(), Some(2.0));
	assert_eq!(out[1].as_bool(), Some(false));
}

#[test]
fn object_text_comes_from_the_host_while_the_metatable_holds_only_index() {
	let (lua, _, _) = setup();
	let out = run(
		&lua,
		"local al = ArrayList.new() local mt = getmetatable(al) local keys = 0 for _ in pairs(mt) do keys = keys + 1 end \
		 return keys, mt == __classmetatables[ArrayList.class], tostring(al):sub(1, 20), tostring(ArrayList.class)",
	);
	// M1: the metatable has the single key `__index`; M6: a class value prints as `class <name>`.
	assert_eq!(out[0].as_number(), Some(1.0));
	assert_eq!(out[1].as_bool(), Some(true));
	assert_eq!(out[2].as_text().as_deref(), Some("java.util.ArrayList@"));
	assert_eq!(
		out[3].as_text().as_deref(),
		Some("class java.util.ArrayList")
	);
}

#[test]
fn a_tostring_added_to_the_metatable_wins_over_the_host_text() {
	let (lua, _, _) = setup();
	let out = run(
		&lua,
		"local al = ArrayList.new() local mt = getmetatable(al) local before = tostring(al) \
		 mt.__tostring = function() return 'mine' end local added = tostring(al) mt.__tostring = nil \
		 return before ~= 'mine', added, tostring(al) == before",
	);
	// M5: a `__tostring` added by a script is honoured; removing it restores the engine's text.
	assert_eq!(out[0].as_bool(), Some(true));
	assert_eq!(out[1].as_text().as_deref(), Some("mine"));
	assert_eq!(out[2].as_bool(), Some(true));
}

#[test]
fn instanceof_follows_the_class_tree() {
	let (lua, _, _) = setup();
	let out = run(
		&lua,
		"local st = Stack.new() return instanceof(st, 'Stack'), instanceof(st, 'ArrayList'), instanceof(st, 'Nope'), \
		 instanceof(nil, 'Stack'), instanceof(5, 'Double'), instanceof('s', 'String'), instanceof(ArrayList.new(), 'Stack')",
	);
	let answers: Vec<_> = out.iter().map(|v| v.as_bool().unwrap()).collect();
	assert_eq!(answers, [true, true, false, false, true, false, false]);
}

#[test]
fn statics_constants_and_object_identity() {
	let (lua, _, _) = setup();
	let out = run(
		&lua,
		"return Integer.SIZE, type(ArrayList.new()), ArrayList.class == ArrayList.new():getClass()",
	);
	assert_eq!(out[0].as_number(), Some(32.0));
	assert_eq!(out[1].as_text().as_deref(), Some("userdata"));
	// The colon form passes the class table as the first argument: rejected (C2).
	assert!(error_text(&lua, "Integer:toString(5)").contains("expected 1 argument, got 2"));
}

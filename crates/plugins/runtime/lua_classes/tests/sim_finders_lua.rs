//! The finder family of `ItemContainer` through Lua (spec `sim/inventory-engine.md` CO7, CO8): the measured container of the spec, the order the
//! functions are called in, and the error a function raises. The same rules run against the stock in `tests/oracle/items/s1_container_ops.lua`.
//!
//! Needs the install's item scripts (the oracle copy named in `.local/config.toml`); without them the tests are skipped.

mod sim_lua;

use pz_lua::Value;
use sim_lua::{Inputs, engine};

/// The container of CO8: two apples, a hammer, and a schoolbag holding a hammer, an apple, an axe and a second schoolbag with one apple.
const MEASURED_CONTAINER: &str = "
	local g = ItemContainer.new()
	local sb = instanceItem('Base.Bag_Schoolbag')
	g:AddItem('Base.Apple') g:AddItem(sb) g:AddItem('Base.Hammer') g:AddItem('Base.Apple')
	sb:getInventory():AddItem('Base.Hammer') sb:getInventory():AddItem('Base.Apple') sb:getInventory():AddItem('Base.Axe')
	local inner = instanceItem('Base.Bag_Schoolbag') sb:getInventory():AddItem(inner) inner:getInventory():AddItem('Base.Apple')
	local function names(list) local t = {} for i = 0, list:size() - 1 do t[#t + 1] = list:get(i):getType() end return table.concat(t, ',') end
";

/// Runs `body` after the measured container and returns what it returns as text; `None` when the scripts are not installed.
fn run(body: &str) -> Option<Vec<String>> {
	let inputs = match Inputs::with_items() {
		Ok(inputs) => inputs,
		Err(reason) => {
			eprintln!("skipped: the install's scripts are not available ({reason})");
			return None;
		}
	};
	let engine = engine(&inputs).expect("the engine starts");
	let source = format!("{MEASURED_CONTAINER}\n{body}");
	let results = engine.lua.eval(&source, "=finders").unwrap_or_else(|e| panic!("{e}"));
	Some(results.iter().map(text_of).collect())
}

fn text_of(value: &Value) -> String {
	match value {
		Value::Number(n) => n.to_string(),
		Value::Bool(flag) => flag.to_string(),
		Value::Nil => "nil".to_owned(),
		other => other.as_text().unwrap_or_default(),
	}
}

// ledger: sim.inventory.find.001
#[test]
fn counts_and_lists_follow_the_scope_of_the_name() {
	let Some(r) = run("return g:getCountType('Apple'), g:getCountTypeRecurse('Apple'), g:getItemCountRecurse('Base.Apple'),
		g:getNumberOfItem('Base.Apple', false, true), names(g:getAllType('Apple')), names(g:getSomeTypeRecurse('Apple', 3)),
		names(g:getAllCategoryRecurse('Weapon', ArrayList.new())), names(g:getItemsFromCategory('Food'))")
	else {
		return;
	};
	assert_eq!(
		r,
		[
			"2",
			"4",
			"4",
			"3",
			"Apple,Apple",
			"Apple,Apple,Apple",
			"Hammer,Hammer,Axe",
			"Apple,Apple"
		]
	);
}

#[test]
fn alternatives_and_script_types_are_text_searches() {
	let Some(r) = run("return g:findItem('Axe/Apple', true, false):getType(), g:findItem('Apple/Axe', true, false):getType(),
		g:findItem('Type:Food', true, false):getType(), g:contains('Axe/Nope', true), g:contains('Base.Axe')")
	else {
		return;
	};
	assert_eq!(r, ["Axe", "Apple", "Apple", "true", "false"]);
}

#[test]
fn broken_items_count_only_when_asked() {
	let Some(r) = run("local hammer = instanceItem('Base.Hammer') hammer:setCondition(0)
		local only = ItemContainer.new() only:AddItem(hammer)
		return only:contains('Base.Hammer', false), only:contains('Base.Hammer', false, true), only:findItem('Base.Hammer', false, true) == hammer")
	else {
		return;
	};
	assert_eq!(r, ["false", "true", "true"]);
}

#[test]
fn a_function_is_called_in_list_order_and_a_first_match_stops_the_calls() {
	let Some(r) = run("local seen = {}
		local function want(type) return function(item) seen[#seen + 1] = item:getType() return item:getType() == type end end
		local found = g:getFirstEvalRecurse(want('Axe'))
		return found:getType(), table.concat(seen, ',')")
	else {
		return;
	};
	assert_eq!(r, ["Axe", "Apple,Bag_Schoolbag,Hammer,Apple,Hammer,Apple,Axe"]);
}

#[test]
fn a_function_that_raises_an_error_leaves_no_error_and_no_match() {
	let Some(r) = run("local ok, found = pcall(function() return g:getFirstEval(function(item) error('raised') end) end)
		return ok, found, g:getCountEval(function(item) error('raised') end)")
	else {
		return;
	};
	assert_eq!(r, ["true", "nil", "0"]);
}

#[test]
fn the_extra_argument_reaches_the_function_and_a_comparison_picks_the_best() {
	let Some(r) = run("local best = g:getBestEvalRecurse(function(item) return item:getCategory() == 'Weapon' end,
			function(a, b) return a:getType() < b:getType() and -1 or 1 end)
		return g:getFirstEvalArg(function(item, arg) return item:getType() == arg end, 'Apple'):getType(), best:getType()")
	else {
		return;
	};
	assert_eq!(r, ["Apple", "Hammer"]);
}

#[test]
fn the_highest_condition_wins_and_the_first_of_equals_stays() {
	let Some(r) = run("local a, b, c = instanceItem('Base.Hammer'), instanceItem('Base.Hammer'), instanceItem('Base.Hammer')
		a:setCondition(3) b:setCondition(7) c:setCondition(7)
		local h = ItemContainer.new() h:AddItem(a) h:AddItem(b) h:AddItem(c)
		return h:getBestCondition('Hammer') == b, h:getBestConditionRecurse('Hammer') == b")
	else {
		return;
	};
	assert_eq!(r, ["true", "true"]);
}

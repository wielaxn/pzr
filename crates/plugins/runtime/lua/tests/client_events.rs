//! The events of the client through the real install's Lua, headless (interface step U5; harness `ui_events` runs the oracle's probes, these are the rules in small): the order
//! of the listeners, what a non-function adds, the listener added or removed while the event runs, the error rule and the unknown event. Needs the install named in
//! `.local/config.toml` and the API list; without them the test says so and passes.

use pz_lua_api::{ClientStart, DEFAULT_SURFACE_LIST, LuaHost};
use pz_probe_kit::config::{oracle_install, repo_root};

fn boot() -> Option<LuaHost> {
	let Ok(install) = oracle_install() else {
		eprintln!("skipped: no install in .local/config.toml");
		return None;
	};
	if !repo_root().join(DEFAULT_SURFACE_LIST).is_file() {
		eprintln!("skipped: no API list at {DEFAULT_SURFACE_LIST}");
		return None;
	}
	Some(LuaHost::boot_client(&install, None, &ClientStart::default()).expect("the client boots"))
}

fn text(
	host: &LuaHost,
	chunk: &str,
) -> String {
	let values = host.lua().eval(chunk, "=test").unwrap_or_else(|e| panic!("{e}"));
	values.first().and_then(|v| v.as_text()).unwrap_or_default()
}

const SETUP: &str = "LuaEventManager.AddEvent('T') seen = {} \
	local function note(name) return function() seen[#seen + 1] = name end end \
	A, B, C = note('A'), note('B'), note('C')";

#[test]
fn listeners_run_in_the_order_added_and_a_function_added_twice_runs_twice() {
	let Some(host) = boot() else {
		return;
	};
	let chunk = format!(
		"{SETUP} Events.T.Add(A) Events.T.Add(B) Events.T.Add(A) Events.T.Add(C) triggerEvent('T') return table.concat(seen, '')"
	);
	assert_eq!(text(&host, &chunk), "ABAC");
	assert_eq!(
		text(&host, "seen = {} Events.T.Remove(A) triggerEvent('T') return table.concat(seen, '')"),
		"BAC",
		"Remove takes the first place of the function"
	);
}

#[test]
fn what_is_not_a_function_of_the_lua_is_not_added() {
	let Some(host) = boot() else {
		return;
	};
	let chunk = format!(
		"{SETUP} Events.T.Add(nil) Events.T.Add({{}}) Events.T.Add(5) Events.T.Add('x') Events.T.Add(print) triggerEvent('T') return #seen .. ''"
	);
	assert_eq!(text(&host, &chunk), "0");
}

#[test]
fn a_listener_added_while_the_event_runs_runs_in_the_same_pass_and_a_removal_skips_the_next_listener_as_the_stock_does()
 {
	let Some(host) = boot() else {
		return;
	};
	let added = format!(
		"{SETUP} Events.T.Add(function() seen[#seen + 1] = 'adder' Events.T.Add(C) end) Events.T.Add(A) triggerEvent('T') return table.concat(seen, '')"
	);
	assert_eq!(text(&host, &added), "adderAC");
	let host = boot().expect("a second client");
	let removing_self = format!(
		"{SETUP} local S = function() seen[#seen + 1] = 'S' Events.T.Remove(S) end Events.T.Add(S) Events.T.Add(A) Events.T.Add(B) triggerEvent('T') return table.concat(seen, '')"
	);
	assert_eq!(
		text(&host, &removing_self),
		"SAB",
		"the next listener still runs when a listener removes itself"
	);
	let host = boot().expect("a third client");
	let removing_earlier = format!(
		"{SETUP} Events.T.Add(A) local R = function() seen[#seen + 1] = 'R' Events.T.Remove(A) end Events.T.Add(R) Events.T.Add(B) Events.T.Add(C) triggerEvent('T') return table.concat(seen, '')"
	);
	assert_eq!(
		text(&host, &removing_earlier),
		"ARC",
		"removing an earlier listener skips the one right after (quirk Q200)"
	);
}

#[test]
fn a_failing_listener_is_logged_and_the_others_still_run_and_the_firing_returns() {
	let Some(host) = boot() else {
		return;
	};
	let chunk = format!(
		"{SETUP} Events.T.Add(A) Events.T.Add(function() error('boom') end) Events.T.Add(B) local ok = pcall(triggerEvent, 'T') return tostring(ok) .. table.concat(seen, '')"
	);
	assert_eq!(text(&host, &chunk), "trueAB");
	assert!(host.log_lines().iter().any(|line| line.contains("boom")));
}

#[test]
fn firing_a_name_no_event_has_makes_the_event_and_logs_it_once() {
	let Some(host) = boot() else {
		return;
	};
	assert_eq!(text(&host, "return tostring(Events.Nobody)"), "nil");
	text(&host, "triggerEvent('Nobody') triggerEvent('Nobody') return ''");
	assert_eq!(text(&host, "return type(Events.Nobody.Add)"), "function");
	let lines = host.log_lines();
	assert_eq!(
		lines
			.iter()
			.filter(|line| line.as_str() == "LuaEventManager: adding unknown event \"Nobody\"")
			.count(),
		1
	);
}

#[test]
fn the_global_trigger_takes_four_arguments_and_the_event_manager_eight() {
	let Some(host) = boot() else {
		return;
	};
	let chunk = "LuaEventManager.AddEvent('N') count = -1 Events.N.Add(function(...) count = select('#', ...) end) \
		triggerEvent('N', 1, 2, 3, 4) local four = count LuaEventManager.triggerEvent('N', 1, 2, 3, 4, 5, 6, 7, 8) local eight = count \
		local ok, message = pcall(triggerEvent, 'N', 1, 2, 3, 4, 5) return four .. ',' .. eight .. ',' .. tostring(ok) .. ',' .. tostring(string.find(message, 'No implementation found for function: triggerEvent', 1, true) ~= nil)";
	assert_eq!(text(&host, chunk), "4,8,false,true");
}

//! The engine half of a timed action through the Lua API, with plain Lua classes standing for the shipped ones (spec/sim/timed-actions.md TA1 to TA10,
//! TA17; player-interaction PJ2, PJ3, PJ5). Needs no game files.

mod sim_lua;

use sim_lua::{Inputs, engine};

/// The Lua every scenario starts from: a player, the multiplier set to 1, a recorder, and a function that makes an action from a table the way the
/// shipped base action does (it builds the engine action and starts it).
const SETUP: &str = r#"
local player = IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), 10781, 9769, 0)
local gt = getGameTime()
gt:setMultiplier(1.0)
gt:setMultiplier(1.0 / gt:getMultiplier())
local seq = {}
local function record(self, what) seq[#seq + 1] = self.name .. "." .. what end
local function action(name, fields)
	local t = {name = name, character = player, maxTime = 3, valid = true, wait = false}
	for k, v in pairs(fields or {}) do t[k] = v end
	function t.isValid(self) return self.valid end
	function t.waitToStart(self) return self.wait end
	function t.start(self) record(self, "start") end
	function t.update(self) record(self, "update") end
	function t.perform(self) record(self, "perform") if self.on_perform then self.on_perform(self) end end
	function t.complete(self) record(self, "complete") end
	function t.stop(self) record(self, "stop") end
	function t.interruptWaitToStart(self) record(self, "interrupt") end
	t.action = LuaTimedActionNew.new(t, player)
	return t
end
local function begin(t) player:StartAction(t.action) return t end
local function tick(n) for _ = 1, n or 1 do player:update() end end
local function log() local s = table.concat(seq, " ") seq = {} return s end
"#;

fn run(scenario: &str) -> String {
	let engine = engine(&Inputs::without_items()).expect("the engine starts");
	let source = format!("{SETUP}\n{scenario}");
	let results = engine.lua.eval(&source, "=timed-actions").unwrap_or_else(|e| panic!("{e}"));
	results.into_iter().next().and_then(|value| value.as_text()).expect("a text result")
}

#[test]
fn the_engine_keeps_the_whole_number_part_of_the_maximum_and_the_table_keeps_its_own() {
	let seen = run("local out = {}
		 for _, time in ipairs({4.8, 7.5, 0.5, 87.5, -0.5, -1}) do
			 local t = action('A', {maxTime = time})
			 out[#out + 1] = t.action:getTime() .. '/' .. t.maxTime
		 end
		 return table.concat(out, ' ')");
	assert_eq!(seen, "4/4.8 7/7.5 0/0.5 87/87.5 0/-0.5 -1/-1");
}

#[test]
fn a_field_the_table_lacks_keeps_the_engine_default_and_later_changes_are_not_seen() {
	let seen = run(
		"local function raw(fields)
			 fields.isValid = function() return true end
			 fields.waitToStart = function() return false end
			 fields.maxTime = 5
			 return LuaTimedActionNew.new(fields, player)
		 end
		 local function stack_after(call, fields)
			 player:StartAction(raw(fields))
			 player[call](player)
			 local left = player:getCharacterActions():size()
			 player:StopAllActionQueue()
			 return left
		 end
		 local late = {stopOnWalk = true}
		 local engine = raw(late)
		 late.stopOnWalk = false
		 player:StartAction(engine)
		 player:StopAllActionQueueWalking()
		 local late_change = player:getCharacterActions():size()
		 return table.concat({stack_after('StopAllActionQueueWalking', {}), stack_after('StopAllActionQueueRunning', {}),
			 stack_after('StopAllActionQueueAiming', {}), stack_after('StopAllActionQueueWalking', {stopOnWalk = false}), late_change}, ' ')",
	);
	assert_eq!(
		seen, "0 0 1 1 0",
		"defaults: stop on walk and run true, stop on aim false; a later change is not seen"
	);
}

#[test]
fn the_first_start_is_inside_the_start_call_and_the_stack_holds_one() {
	let seen = run(
		"local t = begin(action('A'))
		 return log() .. ' stack=' .. player:getCharacterActions():size() .. ' started=' .. tostring(t.action:isStarted())",
	);
	assert_eq!(seen, "A.start stack=1 started=true");
}

#[test]
fn an_action_counts_one_update_per_unit_of_the_multiplier_and_performs_at_its_maximum() {
	let seen = run(
		"local t = begin(action('A', {maxTime = 3}))
		 local deltas = {}
		 for i = 1, 3 do tick() deltas[#deltas + 1] = string.format('%.2f', t.action:getJobDelta()) end
		 return log() .. ' ' .. table.concat(deltas, ',') .. ' stack=' .. player:getCharacterActions():size()",
	);
	assert_eq!(
		seen,
		"A.start A.update A.update A.update A.perform A.complete 0.33,0.67,1.00 stack=0"
	);
}

#[test]
fn a_maximum_of_zero_performs_at_the_first_update_with_delta_zero() {
	let seen = run("local t = begin(action('A', {maxTime = 0}))
		 tick()
		 return log() .. ' ' .. t.action:getJobDelta()");
	assert_eq!(seen, "A.start A.perform A.complete 0");
}

#[test]
fn a_maximum_of_minus_one_never_finishes() {
	let seen = run(
		"local t = begin(action('A', {maxTime = -1}))
		 tick(40)
		 return player:getCharacterActions():size() .. ' ' .. t.action:getJobDelta() .. ' ' .. t.action:getCurrentTime()",
	);
	assert_eq!(seen, "1 0 40");
}

#[test]
fn the_next_start_runs_inside_the_perform_and_before_the_complete_of_the_first() {
	let seen = run("local b = action('B', {maxTime = 2})
		 local a = action('A', {maxTime = 3, on_perform = function() begin(b) end})
		 begin(a)
		 tick(5)
		 return log()");
	assert_eq!(
		seen,
		"A.start A.update A.update A.update A.perform B.start A.complete B.update B.update B.perform B.complete"
	);
}

#[test]
fn only_exactly_true_makes_an_action_valid_and_only_exactly_false_lets_it_start() {
	let seen = run(
		"local out = {}
		 for _, case in ipairs({{valid = 1}, {valid = 'yes'}, {valid = false}, {wait = true}, {wait = 0}}) do
			 local t = begin(action('A', case))
			 tick(4)
			 out[#out + 1] = log() .. '/' .. player:getCharacterActions():size()
			 player:StopAllActionQueue() log()
		 end
		 return table.concat(out, ' | ')",
	);
	assert_eq!(seen, "/0 | /0 | /0 | /1 | /1", "{seen}");
}

#[test]
fn an_action_that_is_not_valid_when_it_begins_is_removed_at_the_next_update_with_no_callback() {
	let seen = run("local t = begin(action('A', {valid = false}))
		 local at_begin = player:getCharacterActions():size() .. ' ' .. log()
		 tick()
		 return at_begin .. ' -> ' .. player:getCharacterActions():size() .. ' ' .. log()");
	assert_eq!(seen, "1  -> 0 ");
}

#[test]
fn a_started_action_that_turns_invalid_is_stopped_without_a_perform() {
	let seen = run("local t = begin(action('A', {maxTime = 10}))
		 tick(2)
		 t.valid = false
		 tick()
		 return log() .. ' stack=' .. player:getCharacterActions():size()");
	assert_eq!(seen, "A.start A.update A.update A.stop stack=0");
}

#[test]
fn the_stop_calls_stop_an_action_by_its_flags_and_call_stop_or_the_waiting_interrupt() {
	let seen = run(
		"local out = {}
		 local function try(call, fields)
			 begin(action('A', fields))
			 player[call](player)
			 out[#out + 1] = (call:sub(19) ~= '' and call:sub(19) or 'Plain') .. ':' .. player:getCharacterActions():size() .. ':' .. log()
			 player:StopAllActionQueue() log()
		 end
		 try('StopAllActionQueue', {stopOnWalk = false, stopOnRun = false})
		 try('StopAllActionQueueWalking', {stopOnWalk = false})
		 try('StopAllActionQueueWalking', {stopOnWalk = true})
		 try('StopAllActionQueueRunning', {stopOnRun = true})
		 try('StopAllActionQueueAiming', {stopOnAim = false})
		 try('StopAllActionQueueAiming', {stopOnAim = true})
		 try('StopAllActionQueueAiming', {stopOnAim = true, wait = true})
		 try('StopAllActionQueueWalking', {wait = true})
		 return table.concat(out, ' | ')",
	);
	assert_eq!(
		seen,
		"Plain:0:A.start A.stop | Walking:1:A.start | Walking:0:A.start A.stop | Running:0:A.start A.stop \
		 | Aiming:1:A.start | Aiming:0:A.start A.stop | Aiming:0: | Walking:0:A.interrupt"
	);
}

#[test]
fn a_force_complete_made_by_start_stands_and_performs_with_no_update() {
	let seen = run("local t = action('A', {maxTime = 50})
		 function t.start(self) record(self, 'start') self.action:forceComplete() end
		 begin(t)
		 tick()
		 return log() .. ' delta=' .. t.action:getJobDelta()");
	assert_eq!(seen, "A.start A.perform A.complete delta=0");
}

#[test]
fn a_forced_stop_stops_and_both_flags_perform_complete_and_then_stop() {
	let seen = run("local a = begin(action('A', {maxTime = 50}))
		 a.action:forceStop()
		 tick()
		 local stop_only = log() .. ' ' .. player:getCharacterActions():size()
		 local b = begin(action('B', {maxTime = 50}))
		 b.action:forceComplete() b.action:forceStop()
		 tick()
		 return stop_only .. ' | ' .. log() .. ' ' .. player:getCharacterActions():size()");
	assert_eq!(seen, "A.start A.stop 0 | B.start B.perform B.complete B.stop 0");
}

#[test]
fn a_looped_action_that_finished_performs_at_every_update_and_stays() {
	let seen = run("local t = begin(action('A', {maxTime = 2, loopedAction = true}))
		 tick(5)
		 return log() .. ' stack=' .. player:getCharacterActions():size()");
	assert_eq!(
		seen,
		"A.start A.update A.update A.perform A.complete A.perform A.complete A.perform A.complete A.perform A.complete stack=1"
	);
}

#[test]
fn an_action_that_waits_for_finished_never_ends_by_its_time() {
	let seen = run("local t = begin(action('A', {maxTime = 2}))
		 t.action:setWaitForFinished(true)
		 tick(6)
		 return log() .. ' stack=' .. player:getCharacterActions():size()");
	assert_eq!(seen, "A.start A.update A.update A.update A.update A.update A.update stack=1");
}

#[test]
fn the_setters_change_the_clock_as_the_spec_says() {
	let seen = run("local t = begin(action('A', {maxTime = 100}))
		 t.action:setJobDelta(0.25)
		 local a = t.action:getCurrentTime() .. '/' .. t.action:getJobDelta()
		 t.action:setCurrentTime(500)
		 local b = t.action:getCurrentTime()
		 t.action:resetJobDelta()
		 t.action:setTime(30.9)
		 local c = t.action:getTime() .. '/' .. t.action:getCurrentTime()
		 t.action:forceStop() t.action:reset()
		 tick()
		 return a .. ' ' .. b .. ' ' .. c .. ' ' .. player:getCharacterActions():size()");
	assert_eq!(seen, "25/0.25 100 30/0 1");
}

#[test]
fn the_stack_list_is_live_and_answers_the_action_it_holds() {
	let seen = run(
		"local list = player:getCharacterActions()
		 local before = list:size() .. tostring(list:isEmpty())
		 local t = begin(action('A'))
		 return before .. ' ' .. list:size() .. ' ' .. tostring(list:contains(t.action)) .. ' ' .. tostring(list:get(0) == t.action)",
	);
	assert_eq!(seen, "0true 1 true true");
}

#[test]
fn a_callback_that_fails_counts_as_having_returned_nothing() {
	let seen = run("local t = action('A')
		 function t.isValid(self) error('broken') end
		 begin(t)
		 tick()
		 return player:getCharacterActions():size() .. ' ' .. log()");
	assert_eq!(seen, "0 ");
}

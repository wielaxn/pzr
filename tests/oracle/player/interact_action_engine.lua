-- Action engine on the server (script-made player, its update called by hand): the clock of a timed action, the end rules and the stop rules.
-- Uses the shipped client classes (sim.oracle.clientlua.001). Output: one JSON line per observation.
local ctx = ...
require "TimedActions/ISBaseTimedAction"
require "TimedActions/ISTimedActionQueue"
local bot = ctx.player()
local gt = getGameTime()
local function fresh(dx) return IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), bot:getX() + (dx or 3), bot:getY(), 0) end

local log = {}
local function note(s) log[#log + 1] = s end
local Act = ISBaseTimedAction:derive("PzrTestAction")
function Act:isValid() return self.valid ~= false end
function Act:start() note("start") end
function Act:update() self.updates = (self.updates or 0) + 1 end
function Act:perform() note("perform@" .. string.format("%.3f", self.action:getJobDelta())); ISBaseTimedAction.perform(self) end
function Act:stop() note("stop"); ISBaseTimedAction.stop(self) end
function Act:new(char, time, opts)
  local o = ISBaseTimedAction.new(self, char)
  o.maxTime = time
  o.stopOnWalk = false; o.stopOnRun = false
  for k, v in pairs(opts or {}) do o[k] = v end
  return o
end
-- ISBaseTimedAction:new is the shipped constructor; adjustMaxTime scales maxTime by moodles and pain, so read it back
local function run(tag, time, opts, steps, hook)
  local p = fresh(3 + (#tag % 5))
  log = {}
  local a = Act:new(p, time, opts)
  ISTimedActionQueue.add(a)
  local deltas, times = {}, {}
  local n = 0
  local acts = p:getCharacterActions()
  for i = 1, steps do
    if hook then hook(p, a, i) end
    p:update()
    n = i
    if acts:size() > 0 then
      local ba = acts:get(0)
      if #deltas < 8 or i % 25 == 0 then deltas[#deltas + 1] = string.format("%d:%.3f", i, ba:getJobDelta()); times[#times + 1] = string.format("%.2f", ba:getCurrentTime()) end
    else
      deltas[#deltas + 1] = i .. ":gone"; break
    end
  end
  ctx.emit({tag = tag, maxTime_set = time, maxTime_used = a.maxTime, mult = gt:getMultiplier(), updates_run = n, remaining = acts:size(), events = table.concat(log, ","), deltas = table.concat(deltas, " "), times = table.concat(times, " ")})
end

local m0 = gt:getMultiplier()
for _, mult in ipairs({1.0, 2.0, 4.5}) do
  gt:setMultiplier(1.0); gt:setMultiplier(mult / gt:getMultiplier())
  run("time100_m" .. mult, 100, {}, 120)
end
gt:setMultiplier(1.0); gt:setMultiplier(1.0 / gt:getMultiplier())
run("time60_default", 60, {}, 80)
run("time0", 0, {}, 5)
run("time1", 1, {}, 5)
run("time-1", -1, {}, 40)
run("forceComplete_at_10", 100, {}, 30, function(p, a, i) if i == 10 then a:forceComplete() end end)
run("forceStop_at_10", 100, {}, 30, function(p, a, i) if i == 10 then a:forceStop() end end)
run("invalid_at_10", 100, {}, 30, function(p, a, i) if i == 10 then a.valid = false end end)
run("loop_60", 60, {loopedAction = true}, 90)
run("waitForFinished_60", 60, {}, 90, function(p, a, i) if i == 1 and a.action then a.action:setWaitForFinished(true) end end)
-- moodle and pain terms of the shipped adjustMaxTime
for _, level in ipairs({0, 1, 2, 3, 4}) do
  local p = fresh(8)
  p:getStats():set(CharacterStat.UNHAPPINESS, level == 0 and 0 or ({20, 50, 70, 90})[level])
  p:update(); p:update()
  local a = Act:new(p, 100)
  ctx.emit({tag = "adjust_unhappy", level = p:getMoodles():getMoodleLevel(MoodleType.UNHAPPY), stat = p:getStats():get(CharacterStat.UNHAPPINESS), maxTime = a:adjustMaxTime(100), tmod = p:getTimedActionTimeModifier()})
end
-- stop rules: a running action is stopped by each of the player-level stop calls
for _, call in ipairs({"StopAllActionQueue", "StopAllActionQueueWalking", "StopAllActionQueueRunning", "StopAllActionQueueAiming"}) do
  for _, flags in ipairs({{}, {stopOnWalk = true}, {stopOnRun = true}, {stopOnAim = true}}) do
    local p = fresh(9)
    log = {}
    local a = Act:new(p, 100, flags)
    ISTimedActionQueue.add(a)
    for i = 1, 5 do p:update() end
    p[call](p)
    ctx.emit({tag = "stop_rule", call = call, stopOnWalk = flags.stopOnWalk or false, stopOnRun = flags.stopOnRun or false, stopOnAim = flags.stopOnAim or false,
      remaining = p:getCharacterActions():size(), events = table.concat(log, ",")})
  end
end
gt:setMultiplier(1.0); gt:setMultiplier(m0 / gt:getMultiplier())

-- pf6: the player's state machine on a script-made character: the state after events and variables, update by update.
-- (Animation clips do not play on the server, so only transitions that depend on events and variables can be seen.)
local function g(o, f, ...) local args = {...}; local ok, v = pcall(function() return o[f](o, unpack(args)) end) if ok then return v end return "err:" .. tostring(v) end
local function names(p)
  local t = {}
  t.state = g(p, "getActionStateName")
  t.cur = g(p, "getCurrentActionContextStateName")
  t.prev = g(p, "getPreviousActionContextStateName")
  t.java = g(p, "getCurrentStateName")
  return t
end
local function run(label, setup, updates, after)
  local p = newp()
  local n0 = names(p)
  local ok, e = pcall(function() if setup then setup(p) end end)
  local seq = {}
  for i = 1, (updates or 3) do
    local ok2, e2 = pcall(function() p:update() end)
    local nm = names(p)
    seq[#seq + 1] = tostring(nm.state) .. "/" .. tostring(nm.java)
    if after then pcall(function() after(p, i) end) end
  end
  ctx.emit({kind = "mach", label = label, start = n0.state .. "/" .. tostring(n0.java), setup_ok = tostring(ok), err = ok and "" or tostring(e), seq = table.concat(seq, " ")})
end
local function ev(name) return function(p) p:getActionContext():reportEvent(name) end end
run("initial", nil, 2)
for _, e in ipairs({"EventSitOnGround", "EventSitOnFurniture", "EventGetOnBed", "EventFitness", "EventFishing", "EventEmote", "EventClimbFence", "EventClimbWindow", "EventClimbWall",
                    "EventClimbRope", "EventClimbLadder", "EventOpenWindow", "EventCloseWindow", "EventSmashWindow", "EventForceOpenDoorLeft", "EventForceOpenWindow", "collideWithWall", "wasBumped", "EventDoExt"}) do
  breathe()
  run("event_" .. e, ev(e), 3)
end
run("two_events_same_update", function(p) p:getActionContext():reportEvent("EventSitOnGround"); p:getActionContext():reportEvent("EventFitness") end, 3)
run("event_then_idle_again", ev("EventSitOnGround"), 6, function(p, i) if i == 2 then p:getActionContext():clearEvent("EventSitOnGround") end end)
run("knockeddown_flag", function(p) p:setKnockedDown(true) end, 4)
run("falling_flag", function(p) p:setbFalling(true) end, 3)
run("aim_flag", function(p) p:setIsAiming(true) end, 3)
run("aim_variable", function(p) p:setVariable("aim", true) end, 3)
run("hit_reaction", function(p) p:setHitReaction("HitReaction"); p:getActionContext():reportEvent("washit") end, 4)
run("hit_reaction_bite", function(p) p:setHitReaction("Bite"); p:getActionContext():reportEvent("washit") end, 4)
run("hit_reaction_endDeath", function(p) p:setHitReaction("EndDeath"); p:getActionContext():reportEvent("washit") end, 4)
run("hit_reaction_floor", function(p) p:setHitReaction("Floor"); p:getActionContext():reportEvent("washit") end, 4)
run("bumped_stagger", function(p) p:setBumpType("left"); p:setVariable("BumpDone", false); p:getActionContext():reportEvent("wasBumped") end, 4)
run("bumped_fall", function(p) p:setBumpType("left"); p:setBumpFall(true); p:setVariable("BumpDone", false); p:getActionContext():reportEvent("wasBumped") end, 4)
run("sitonground_flag_then_move", function(p) p:setSitOnGround(true); p:getActionContext():reportEvent("EventSitOnGround") end, 3)
run("dead_in_air", function(p) p:setHealth(0) end, 3)
run("performing_action", function(p) p:setVariable("IsPerformingAnAction", true) end, 3)
run("moving_flag", function(p) p:setMoving(true) end, 3)
run("running_flag", function(p) p:setMoving(true); p:setRunning(true) end, 3)
run("sprint_flag", function(p) p:setMoving(true); p:setSprinting(true) end, 3)
-- the previous-state history
run("history", function(p) p:getActionContext():reportEvent("EventSitOnGround") end, 3, function(p, i) if i == 1 then p:getActionContext():reportEvent("EventClimbFence") end end)
ctx.emit({kind = "end"})

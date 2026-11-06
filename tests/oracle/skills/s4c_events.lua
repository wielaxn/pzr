-- s4c: events fired by experience changes (one line per case; the checker compares them with the model)
local ctx = ...
local p0 = ctx.player()
local function newp() return IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), p0:getX() + 3, p0:getY(), 0) end
local C = Perks.Cooking
local ev = {}
Events.LevelPerk.Add(function(pl, perk, lvl, up) ev[#ev+1] = "L" .. tostring(lvl) .. (up and "+" or "-") end)
Events.AddXP.Add(function(pl, perk, amount) ev[#ev+1] = "A" .. string.format("%.4g", amount) end)
local function take() local s = table.concat(ev, " ") ev = {} return s end
for _, start in ipairs({ 0, 1, 3, 5, 9, 10 }) do
  for _, amount in ipairs({ 10, 80, 300, 700, 3000, 6000, -1, -10, -300, -6000, 0 }) do
    local p = newp(); local xp = p:getXp()
    for _ = 1, start do p:LevelPerk(C) end
    xp:AddXP(C, 400, false, false, false)
    take()
    xp:AddXP(C, amount, false, false, false)
    ctx.emit({kind = "events", id = string.format("start%d.a400.then%s", start, tostring(amount)), events = take(), xp = xp:getXP(C), level = p:getPerkLevel(C)})
  end
end
-- player-level calls
do
  local p = newp()
  p:LevelPerk(C); local a = take()
  p:LoseLevel(C); local b = take()
  p:LoseLevel(C); local c = take()
  p:setPerkLevelDebug(C, 7); local d = take()
  p:getXp():setXPToLevel(C, 5); local e = take()
  p:setPerkLevelDebug(C, 10); p:LevelPerk(C); local f = take()
  ctx.emit({kind = "events", id = "calls", events = table.concat({ "LevelPerk:" .. a, "LoseLevel:" .. b, "LoseLevel0:" .. c, "debug:" .. d, "setXPToLevel:" .. e, "LevelPerk10:" .. f }, " | ")})
end
-- boosted add: event amount, sandbox multiplier
do
  local p = newp(); p:getXp():setPerkBoost(C, 3)
  p:getXp():AddXP(C, 100, false, true, false)
  ctx.emit({kind = "events", id = "boosted", events = take()})
  p:getXp():AddXP(C, 100000, false, false, false)
  ctx.emit({kind = "events", id = "up to max", events = take()})
  p:getXp():AddXP(C, 50, false, false, false)
  ctx.emit({kind = "events", id = "add at max", events = take()})
end
ctx.emit({kind = "end"})

-- c2 (client): the endurance statistic against the Fitness level: recovery standing at endurance 0.3, and the cost of sprinting from 1.0,
-- at Fitness 0, 2, 5, 8, 10 (the level set directly). The mod's per-update rows (tag) carry the endurance.
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local C = M.CENTRE
local function setEndurance(v) p:getStats():set(CharacterStat.ENDURANCE, v) end
for _, level in ipairs({ 0, 2, 5, 8, 10 }) do
  p:setPerkLevelDebug(Perks.Fitness, level)
  Pz.log({ ev = "fitness_level", level = p:getPerkLevel(Perks.Fitness) })
  Pz.tpHold(C.x, C.y, 0, 45)
  Pz.wait(60)
  setEndurance(0.3)
  Pz.wait(2)
  Pz.rec("fit" .. level .. "_recover")
  Pz.wait(20 * 60)
  Pz.rec(nil)
  Pz.tpHold(C.x, C.y, 0, 45)
  Pz.wait(60)
  setEndurance(1.0)
  Pz.wait(2)
  Pz.rec("fit" .. level .. "_sprint")
  local n0 = Pz.n()
  local function leg(keys) M.hold(keys, true) local l0 = Pz.n() while Pz.n() - l0 < 100 and Pz.n() - n0 < 15 * 60 do Pz.wait(1) end M.release(keys) end
  while Pz.n() - n0 < 15 * 60 do leg({ "alt", "s", "d" }) leg({ "alt", "w", "a" }) end
  Pz.rec(nil)
end
Pz.done()

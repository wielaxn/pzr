-- Endurance: the statistic at every update while standing, walking, running and sprinting, and its recovery afterwards.
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local C = M.CENTRE
local function setEndurance(v) p:getStats():set(CharacterStat.ENDURANCE, v) end

local function phase(tag, start, gaitKeys, seconds, leg)
    Pz.tpHold(C.x, C.y, 0, 45)
    Pz.wait(60)
    setEndurance(start)
    Pz.wait(2)
    Pz.rec(tag)
    if gaitKeys then M.shuttle(gaitKeys, seconds, leg or 150) else Pz.wait(seconds * 60) end
    Pz.rec(nil)
end

phase("end_stand_from_050", 0.5, nil, 25)
phase("end_walk", 1.0, {}, 25)
phase("end_run", 1.0, { "shift" }, 25, 120)
phase("end_sprint", 1.0, { "alt" }, 25, 100)
phase("end_recover_after_sprint", 0.3, nil, 25)
if not Pz.suite then Pz.done() end

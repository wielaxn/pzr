-- Stairs with a run-up (spec/sim/player-locomotion.md PL-Z): the walking and running speed on the stair squares once the gait has reached its steady speed,
-- coming from 7 tiles south of the bottom step (stairs along y at x = 10771, bottom step y = 10167, top step y = 10165, see tests/oracle/motion/terrain2.lua).
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local cell = getCell()
local NORTH, SOUTH = { "w", "d" }, { "s", "a" }
local SETTLE = 60

local free = true
for y = 10168, 10175 do
	local sq = cell:getGridSquare(10771, y, 0)
	local nx = cell:getGridSquare(10771, y - 1, 0)
	if not sq or not sq:isFree(false) or (nx and sq:isBlockedTo(nx)) then free = false end
	Pz.log({ ev = "stairs_runup_square", y = y, exists = sq ~= nil, free = sq and sq:isFree(false) })
end
if not free then Pz.log({ ev = "stairs_runup_blocked" }) if not Pz.suite then Pz.done() end return end

local gaitList = { { "walk", {} }, { "run", { "shift" } }, { "sprint", { "alt" } } }
local reps = 2
if Pz.quick then gaitList = { gaitList[1], gaitList[2] } reps = 1 end
for _, gait in ipairs(gaitList) do
	for rep = 1, reps do
		Pz.tpHold(10771.5, 10175.5, 0, 60, 6)
		Pz.wait(SETTLE)
		M.quiet(false)
		p:getStats():set(CharacterStat.ENDURANCE, 1.0)
		Pz.tpHold(10771.5, 10175.5, 0, 15, 6)
		Pz.wait(10)
		local keys = {}
		for _, k in ipairs(gait[2]) do keys[#keys + 1] = k end
		for _, k in ipairs(NORTH) do keys[#keys + 1] = k end
		M.run("stairs_runup_" .. gait[1] .. "_" .. rep, keys, 13, 900, 10771.5, 10175.5)
	end
end
if not Pz.suite then Pz.done() end

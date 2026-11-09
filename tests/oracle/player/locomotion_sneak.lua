-- Sneaking at full endurance (spec/sim/player-locomotion.md PL-N): the speed variables and the speed of a sneaking player with the endurance statistic reset to 1
-- before every stretch (the earlier sneak stretches ran at endurance level 2: the variables 0.5 and 0.35 they read were the endurance penalty, not the crouch).
-- Also crouching beside a wall (the low sneak pose) and the toggle key. Run: python3 tools/oracle/client_motion.py --accept-tos --label player-sneak --script tests/oracle/player/locomotion_sneak.lua
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local C = M.CENTRE
local function tap(key) Pz.key(key, true) Pz.wait(3) Pz.key(key, false) Pz.wait(40) end

local function fullEndurance()
	local stats = p:getStats()
	stats:set(CharacterStat.ENDURANCE, 1.0)
end

local function readVars(tag)
	Pz.log({ ev = "vars", tag = tag, walk = Pz.call(p, "getVariableFloat", "WalkSpeed", -99), run = Pz.call(p, "getVariableFloat", "RunSpeed", -99),
		sneaking = Pz.call(p, "isSneaking"), nearWall = Pz.call(p, "isNearWallCrouching"), endurance = p:getStats():get(CharacterStat.ENDURANCE),
		idle = Pz.call(p, "getVariableFloat", "IdleSpeed", -99), limp = Pz.call(p, "getVariableFloat", "sneakLimpSpeedScale", -99) })
end

local dirs = { { "E", { "s", "d" } }, { "N", { "w", "d" } }, { "SE", { "s" } } }
local gaits = { { "walk", {} }, { "run", { "shift" } }, { "sprint", { "alt" } } }
if Pz.quick then dirs = { dirs[1], dirs[2] } gaits = { gaits[1], gaits[2] } end

-- standing (control) and sneaking, three directions, three gaits
for _, stance in ipairs({ "stand", "sneak" }) do
	if stance == "sneak" and not Pz.call(p, "isSneaking") then tap("c") end
	Pz.log({ ev = "stance", stance = stance, sneaking = Pz.call(p, "isSneaking") })
	for _, d in ipairs(dirs) do
		for _, g in ipairs(gaits) do
			if not M.upright() then Pz.log({ ev = "player_down" }) return end
			Pz.tpHold(C.x, C.y, 0, 45)
			Pz.wait(60)
			fullEndurance()
			Pz.wait(2)
			readVars(stance .. "_" .. g[1] .. "_" .. d[1])
			local keys = {}
			for _, k in ipairs(g[2]) do keys[#keys + 1] = k end
			for _, k in ipairs(d[2]) do keys[#keys + 1] = k end
			M.run(stance .. "_" .. g[1] .. "_" .. d[1], keys, 7, 600, C.x, C.y)
		end
	end
end

-- crouching beside the west face of the wall at x = 10725 (inside the room): the low pose; walk along the wall north to south
if not Pz.call(p, "isSneaking") then tap("c") end
for _, off in ipairs({ 0.5, 1.5, 2.5 }) do
	Pz.tpHold(10725 - off, 10269.5, 0, 60, 6)
	Pz.wait(60)
	fullEndurance()
	Pz.wait(2)
	readVars("wall_off" .. off)
end
Pz.tpHold(10724.5, 10269.5, 0, 60, 6)
Pz.wait(60)
fullEndurance()
M.run("sneak_wall_walk_S", { "s", "a" }, 3, 600, 10724.5, 10269.5)
tap("c")
if not Pz.suite then Pz.done() end

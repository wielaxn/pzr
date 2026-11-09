-- Drunkenness and the move direction (spec/sim/player-locomotion.md PL-D1): the source has a routine that scrambles the move direction and trips a sprinter when the
-- drunk moodle is above level 1, but nothing calls it. This walks and sprints east for 8 tiles at intoxication 90 (moodle level read back) and records the track.
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local C = M.CENTRE
local EAST = { "s", "d" }
local stats = p:getStats()

stats:set(CharacterStat.INTOXICATION, 90)
Pz.wait(30)
Pz.log({ ev = "drunk_moodle", level = p:getMoodles():getMoodleLevel(MoodleType.DRUNK), intoxication = stats:get(CharacterStat.INTOXICATION) })
for _, gait in ipairs({ { "walk", {} }, { "run", { "shift" } }, { "sprint", { "alt" } } }) do
	for rep = 1, (Pz.quick and 1 or 3) do
		if not M.upright() then Pz.log({ ev = "player_down" }) break end
		Pz.tpHold(C.x, C.y, 0, 45)
		Pz.wait(60)
		stats:set(CharacterStat.INTOXICATION, 90)
		stats:set(CharacterStat.ENDURANCE, 1.0)
		local keys = {}
		for _, k in ipairs(gait[2]) do keys[#keys + 1] = k end
		for _, k in ipairs(EAST) do keys[#keys + 1] = k end
		M.run("drunk_" .. gait[1] .. "_" .. rep, keys, 8, 900, C.x, C.y)
		Pz.log({ ev = "drunk_end", gait = gait[1], rep = rep, x = p:getX(), y = p:getY(), state = Pz.call(p, "getCurrentStateName"), level = p:getMoodles():getMoodleLevel(MoodleType.DRUNK) })
	end
end
stats:set(CharacterStat.INTOXICATION, 0)
if not Pz.suite then Pz.done() end

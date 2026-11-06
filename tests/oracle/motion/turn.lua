-- Turn rate: the character stands (or walks) facing one way and the direction keys change to another; the facing angle is recorded at every update.
local M = Pz.lib("lib.lua")
M.quiet(true)
local p = Pz.player()
local CENTRE = M.CENTRE
local DIRS = { N = { "w", "d" }, NE = { "d" }, E = { "s", "d" }, SE = { "s" }, S = { "s", "a" }, SW = { "a" }, W = { "w", "a" }, NW = { "w" } }
-- (from, to) pairs: 45, 90, 135 and 180 degrees both ways
local PAIRS = { { "E", "SE" }, { "E", "S" }, { "E", "SW" }, { "E", "W" }, { "N", "NE" }, { "N", "E" }, { "N", "SE" }, { "N", "S" }, { "NE", "SW" }, { "SE", "NW" } }

local function turnTest(tag, a, b, gaitKeys, walkFirst)
    Pz.tpHold(CENTRE.x, CENTRE.y, 0, 45)
    Pz.wait(60)
    local keysA, keysB = {}, {}
    for _, k in ipairs(gaitKeys) do keysA[#keysA + 1] = k keysB[#keysB + 1] = k end
    for _, k in ipairs(DIRS[a]) do keysA[#keysA + 1] = k end
    for _, k in ipairs(DIRS[b]) do keysB[#keysB + 1] = k end
    Pz.rec(tag)
    Pz.wait(20)
    M.hold(keysA, true)
    Pz.wait(walkFirst and 90 or 30)   -- facing settles on a
    Pz.log({ ev = "switch", tag = tag })
    M.release(keysA)
    if not walkFirst then Pz.wait(60) end
    M.hold(keysB, true)
    Pz.wait(90)
    M.release(keysB)
    Pz.wait(40)
    Pz.rec(nil)
end

for _, pr in ipairs(PAIRS) do
    turnTest("turn_stand_" .. pr[1] .. "_" .. pr[2], pr[1], pr[2], {}, false)
end
for _, pr in ipairs(PAIRS) do
    turnTest("turn_walk_" .. pr[1] .. "_" .. pr[2], pr[1], pr[2], {}, true)
end
for _, pr in ipairs({ { "E", "W" }, { "N", "S" }, { "E", "S" } }) do
    turnTest("turn_run_" .. pr[1] .. "_" .. pr[2], pr[1], pr[2], { "shift" }, true)
end
if not Pz.suite then Pz.done() end

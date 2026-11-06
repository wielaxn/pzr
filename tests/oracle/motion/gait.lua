-- Gait speed: walk, run, sprint and the sneak variants along straight free lines; every update recorded under the tag.
local M = Pz.lib("lib.lua")
M.quiet()

local function gait(tag, line, keys, tiles, cap, from_end)
    local x0, y0 = M.place(line, from_end)
    M.run(tag, keys, tiles, cap, x0, y0)
end

local function tap(key) Pz.key(key, true) Pz.wait(3) Pz.key(key, false) Pz.wait(30) end

-- world directions from the keys: s+d east, w+a west, w+d north, s+a south; s alone south-east, w alone north-west
gait("walk_e", M.EAST, { "s", "d" }, 40, 3000)
gait("run_e", M.EAST, { "shift", "s", "d" }, 60, 3000)
gait("sprint_e", M.EAST, { "alt", "s", "d" }, 80, 3000)
gait("walk_s", M.SOUTH, { "s", "a" }, 40, 3000)
gait("run_s", M.SOUTH, { "shift", "s", "a" }, 60, 3000)
gait("walk_se", M.SE, { "s" }, 30, 3000)
gait("run_se", M.SE, { "shift", "s" }, 38, 3000)
gait("sprint_se", M.SE, { "alt", "s" }, 38, 3000)
tap("c")
gait("sneak_walk_e", M.EAST, { "s", "d" }, 25, 3000)
gait("sneak_run_e", M.EAST, { "shift", "s", "d" }, 40, 3000)
tap("c")
Pz.done()

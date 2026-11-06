-- Speed by direction: from the middle of an open field walk, run and sprint in the eight directions of the keyboard.
local M = Pz.lib("lib.lua")
M.quiet(true)
local p = Pz.player()
local CENTRE = M.CENTRE
local DIRS = { N = { "w", "d" }, NE = { "d" }, E = { "s", "d" }, SE = { "s" }, S = { "s", "a" }, SW = { "a" }, W = { "w", "a" }, NW = { "w" } }
local ORDER = { "N", "NE", "E", "SE", "S", "SW", "W", "NW" }
local GAITS = { walk = {}, run = { "shift" }, sprint = { "alt" } }
local GORDER = { "walk", "run", "sprint" }
local TILES = 11

for _, g in ipairs(GORDER) do
    for _, d in ipairs(ORDER) do
        Pz.tpHold(CENTRE.x, CENTRE.y, 0, 45)
        Pz.wait(30)
        M.quiet(true)
        local keys = {}
        for _, k in ipairs(GAITS[g]) do keys[#keys + 1] = k end
        for _, k in ipairs(DIRS[d]) do keys[#keys + 1] = k end
        M.run("rose_" .. g .. "_" .. d, keys, TILES, 600, CENTRE.x, CENTRE.y)
    end
end
if not Pz.suite then Pz.done() end

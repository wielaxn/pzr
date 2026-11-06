-- Frame rate and displacement: the same walk and run at frame caps 30, 60 and 144 (the game's cap list index 13, 10, 5): speed in tiles per second
-- must not change, the step per update scales with the frame time. Moves north: the east arm of the field has a slow stretch.
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local CENTRE = M.CENTRE
local CAPS = { { name = "cap30", index = 13 }, { name = "cap144", index = 5 }, { name = "cap60", index = 10 } }

for _, c in ipairs(CAPS) do
    local core = getCore()
    for _, fn in ipairs({ "setFramerate", "setOptionFramerate" }) do
        if core[fn] then core[fn](core, c.index) end
    end
    Pz.wait(180)
    for _, g in ipairs({ { "walk", { "w", "d" } }, { "run", { "shift", "w", "d" } } }) do
        Pz.tpHold(CENTRE.x, CENTRE.y, 0, 45)
        Pz.wait(60)
        M.run(c.name .. "_" .. g[1], g[2], 9, 900, CENTRE.x, CENTRE.y)
    end
end
if not Pz.suite then Pz.done() end

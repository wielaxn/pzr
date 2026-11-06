-- Aiming movement: the character faces the mouse; walking toward it, away from it (backwards) and across (strafing); with and without the run key.
local M = Pz.lib("lib.lua")
M.quiet(true)
local p = Pz.player()
local CENTRE = M.CENTRE
local TILES = 8
-- the mouse is put to the right of the character (screen), then above it; keys are screen directions
local FACINGS = {
    right = { mouse = { 900, 360 }, forward = "d", back = "a", left = "w", rightward = "s" },
    up = { mouse = { 640, 100 }, forward = "w", back = "s", left = "a", rightward = "d" },
}
local MOVES = { "forward", "back", "left", "rightward" }

for _, fname in ipairs({ "right", "up" }) do
    local f = FACINGS[fname]
    for _, run in ipairs({ false, true }) do
        for _, mv in ipairs(MOVES) do
            Pz.tpHold(CENTRE.x, CENTRE.y, 0, 45)
            Pz.wait(30)
            Pz.mouse(f.mouse[1], f.mouse[2])
            Pz.key("ctrl", true)
            Pz.wait(40)
            local keys = {}
            if run then keys[#keys + 1] = "shift" end
            keys[#keys + 1] = f[mv]
            M.run("aim_" .. fname .. (run and "_run_" or "_walk_") .. mv, keys, TILES, 500, CENTRE.x, CENTRE.y)
            Pz.key("ctrl", false)
            Pz.wait(30)
        end
    end
end
if not Pz.suite then Pz.done() end

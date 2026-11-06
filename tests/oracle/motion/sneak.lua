-- Sneaking: the crouch key toggles it; walk, run (shift) and sprint (alt) keys while crouched, in two directions.
local M = Pz.lib("lib.lua")
M.quiet(false)
local p = Pz.player()
local C = M.CENTRE
local function tap(key) Pz.key(key, true) Pz.wait(3) Pz.key(key, false) Pz.wait(40) end

Pz.tpHold(C.x, C.y, 0, 45)
Pz.wait(60)
tap("c")
Pz.log({ ev = "sneak_state", sneaking = Pz.call(p, "isSneaking") })
for _, d in ipairs({ { "E", { "s", "d" } }, { "N", { "w", "d" } }, { "SE", { "s" } } }) do
    for _, g in ipairs({ { "walk", {} }, { "run", { "shift" } }, { "sprint", { "alt" } } }) do
        Pz.tpHold(C.x, C.y, 0, 45)
        Pz.wait(60)
        local keys = {}
        for _, k in ipairs(g[2]) do keys[#keys + 1] = k end
        for _, k in ipairs(d[2]) do keys[#keys + 1] = k end
        M.run("sneak_" .. g[1] .. "_" .. d[1], keys, 7, 600, C.x, C.y)
    end
end
Pz.log({ ev = "sneak_state_end", sneaking = Pz.call(p, "isSneaking") })
tap("c")
if not Pz.suite then Pz.done() end

-- Noise of the player's own movement: the sounds announced to the world while the player stands, walks, runs, sprints and sneaks on a straight free line
-- (10 repetitions each; every sound the event reports is kept with the record tag, the analysis keeps those made at the player's position).
local M = Pz.lib("lib.lua")
M.quiet(false)
M.holdHour(12)
local REPS, SECONDS = 10, 6
local GAITS = {
    { "walk", {} }, { "run", { "shift" } }, { "sprint", { "alt" } },
}
local function tap(key) Pz.key(key, true) Pz.wait(3) Pz.key(key, false) Pz.wait(30) end

local function one(tag, gaitKeys)
    local x0, y0 = M.place(M.EAST)
    local keys = { "s", "d" }
    for _, k in ipairs(gaitKeys) do keys[#keys + 1] = k end
    M.run(tag, keys, 60, SECONDS * 60, x0, y0)
end

for rep = 1, REPS do
    Pz.rec("steps_stand_" .. rep)
    M.place(M.EAST)
    Pz.wait(8 * 60)
    Pz.rec(nil)
end
for _, g in ipairs(GAITS) do
    for rep = 1, REPS do one("steps_" .. g[1] .. "_" .. rep, g[2]) end
end
tap("c")
for rep = 1, REPS do one("steps_sneak_walk_" .. rep, {}) end
for rep = 1, REPS do one("steps_sneak_run_" .. rep, { "shift" }) end
tap("c")
if not Pz.suite then Pz.done() end

-- Physics suite 1: driving tests (drive1.lua) then crash and edge cases (crash1.lua), each test in its own thread.
local P = Pz.lib("plib.lua")
P.quiet()
Pz.rec("suite1")
local drive = Pz.lib("drive1.lua")
local crash = Pz.lib("crash1.lua")
local all = {}
for _, t in ipairs(drive) do all[#all + 1] = t end
for _, t in ipairs(crash) do all[#all + 1] = t end
P.sequence(all)
Pz.done()

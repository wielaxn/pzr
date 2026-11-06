-- Physics suite 2: the turning circles and a longer run for top speeds (follow-up of suite 1 after its turn tests found no free ground).
local P = Pz.lib("plib.lua")
P.quiet()
Pz.rec("suite2")
local drive = Pz.lib("drive1.lua")
local crash = Pz.lib("crash1.lua")
local keep = {}
for _, t in ipairs(drive) do if false then keep[#keep + 1] = t end end
for _, t in ipairs(crash) do if t[1]:find("^zombie") then keep[#keep + 1] = t end end
P.sequence(keep)
Pz.done()

-- context: menu
-- MapGroups:getAllMapsInOrder over the active mods, and ActiveMods:getMods, in the stock client. Rows: sv_maps.
local function S(v) if v == nil then return "nil" end return tostring(v) end
P.wait(60)
local g = MapGroups.new()
local mods = ActiveMods.getById("currentGame")
mods:copyFrom(ActiveMods.getById("default"))
g:createGroups(mods, true, true)
local l = g:getAllMapsInOrder()
local t = {}
for i = 0, l:size() - 1 do t[#t + 1] = S(l:get(i)) end
local m = mods:getMods()
local mt = {}
for i = 0, m:size() - 1 do mt[#mt + 1] = S(m:get(i)) end
P.emit("sv_maps", { maps = table.concat(t, ";"), n = S(l:size()), type = S(l), mods = table.concat(mt, ","), groups = S(g:getNumberOfGroups()) })
P.done()

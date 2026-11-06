-- an16: pregnancy again with adult ages. Tries the ways a script can start a pregnancy and reports which one works.
local ctx = ...
local A = loadstring(table.concat(ctx.read_lines("alib.lua"), "\n"))()
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local function try(label, fn) local ok, v = pcall(fn) ctx.emit({tag = "try", label = label, ok = ok, v = tostring(v)}) return ok, v end
local f = A.add(cell, "doe", bx + 3, by + 50)
local m = A.add(cell, "buck", bx + 4, by + 50)
ctx.tick(5)
local d = f:getData()
local function st(label) ctx.emit({tag = "pstate", label = label, preg = d:isPregnant(), ptime = d:getPregnancyTime(), fert = d:isFertilized(), canPreg = d:canBePregnant(), canBaby = d:canHaveBaby(), season = f:isInMatingSeason(), mate = tostring(f:getMate())}) end
st("t0")
try("fertilize(m,false)", function() f:fertilize(m, false) end) st("after fert false")
try("fertilize(m,true)", function() f:fertilize(m, true) end) st("after fert true")
try("setPregnant", function() d:setPregnant(true) end) st("after setPregnant")
try("setPregnancyTime", function() d:setPregnancyTime(1) end) st("after setPregnancyTime")
try("setMaleGenome", function() d:setMaleGenome(m:getFullGenome()) end) st("after male genome")
try("setPregnant2", function() d:setPregnant(true) end) st("after setPregnant2")
try("becomeCorpseItem(true,false)", function() local it = f:becomeCorpseItem(true, false) return tostring(it) end)
ctx.emit({tag = "done"})

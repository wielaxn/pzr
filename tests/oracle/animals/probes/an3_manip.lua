-- an3: what a script can set on an animal and how it reacts: hunger/thirst/health, age and stage change, the stats modifier option.
local ctx = ...
local A = loadstring(table.concat(ctx.read_lines("alib.lua"), "\n"))()
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local gt = getGameTime()
local function try(label, fn) local ok, v = pcall(fn) ctx.emit({tag = "try", label = label, ok = ok, v = tostring(v)}) return ok and v or nil end
local function mk(kind, i) return A.add(cell, kind, bx + 2 + (i % 6) * 3, by + 3 + math.floor(i / 6) * 3) end
-- setters
local a = mk("hen", 0)
ctx.tick(5)
try("stats set hunger", function() a:getStats():set(CharacterStat.HUNGER, 0.5) return a:getHunger() end)
try("stats set thirst", function() a:getStats():set(CharacterStat.THIRST, 0.25) return a:getThirst() end)
try("stats set stress", function() a:getStats():set(CharacterStat.STRESS, 0.1) return a:getStress() end)
try("setHealth", function() a:setHealth(0.9) return a:getHealth() end)
try("setAge", function() a:getData():setAge(130) return tostring(a:getData():getAge()) .. " hours=" .. tostring(a:getHoursSurvived()) end)
try("setWeight", function() a:getData():setWeight(3.0) return a:getData():getWeight() end)
try("hours set", function() a:setHoursSurvived(1000) return a:getHoursSurvived() end)
-- E1: starvation and thirst, 4 kinds, hunger 0.5 for 48 h, then both at 1
local kinds = {"hen", "cow", "ewe", "sow", "cockerel", "turkeyhen"}
local an = {}
for i, k in ipairs(kinds) do an[k] = mk(k, i) end
ctx.tick(5)
local function row(label) local t = {tag = "e1", label = label, rows = {}} for _, k in ipairs(kinds) do t.rows[k] = A.read(an[k]) end ctx.emit(t) end
for _, k in ipairs(kinds) do an[k]:getStats():set(CharacterStat.HUNGER, 0.6) an[k]:getStats():set(CharacterStat.THIRST, 0.0) end
row("h0.6")
for h = 1, 24 do A.hours(ctx, 1, 1) row("a" .. h) end
for _, k in ipairs(kinds) do an[k]:getStats():set(CharacterStat.HUNGER, 0.0) an[k]:getStats():set(CharacterStat.THIRST, 0.6) end
row("t0.6")
for h = 1, 24 do A.hours(ctx, 1, 1) row("b" .. h) end
for _, k in ipairs(kinds) do an[k]:getStats():set(CharacterStat.HUNGER, 0.95) an[k]:getStats():set(CharacterStat.THIRST, 0.95) end
row("both0.95")
for h = 1, 36 do A.hours(ctx, 1, 1) row("c" .. h) end
ctx.emit({tag = "done"})

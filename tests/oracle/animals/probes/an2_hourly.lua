-- an2: every animal type parked in the loaded area for 72 clock hours, one hour at a time. One line per hour with a row per type.
local ctx = ...
local A = loadstring(table.concat(ctx.read_lines("alib.lua"), "\n"))()
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
local gt = getGameTime()
local types = {}
for k, _ in pairs(AnimalDefinitions.animals) do types[#types + 1] = k end
table.sort(types)
local animals = {}
for i, k in ipairs(types) do
  local ok, a = pcall(A.add, cell, k, bx + 2 + (i % 6) * 3, by + 3 + math.floor(i / 6) * 3)
  if ok and a then animals[k] = a else ctx.emit({tag = "addfail", kind = k, err = tostring(a)}) end
end
local function snap(label)
  local t = {tag = "hour", label = label, clock = gt:getWorldAgeHours(), rows = {}}
  for _, k in ipairs(types) do if animals[k] then t.rows[k] = A.read(animals[k]) end end
  ctx.emit(t)
end
ctx.tick(10)
for _, k in ipairs(types) do if animals[k] then local t = A.derived(animals[k]) t.tag = 'derived' t.kind2 = k ctx.emit(t) end end
snap(0)
for h = 1, 72 do
  A.hours(ctx, 1, 2)
  snap(h)
end
-- jumps of several hours at once on the same animals
local gt0 = gt:getTimeOfDay()
gt:setTimeOfDay((gt0 + 5) % 24); ctx.tick(5); snap("jump5")
gt:setTimeOfDay((gt:getTimeOfDay() + 5) % 24); ctx.tick(5); snap("jump5b")
ctx.emit({tag = "done"})

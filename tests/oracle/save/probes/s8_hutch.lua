-- S8: live animal records: a hen hutch with animals inside and in nest boxes, and the per-type egg and wool settings the record depends on.
local ctx = ...
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
ctx.emit({tag = "bot", x = bx, y = by, z = p:getZ()})
local function try(label, fn) local ok, v = pcall(fn) ctx.emit({label = label, ok = ok, v = tostring(v)}) return ok and v or nil end
local kinds = {"cow", "bull", "cowcalf", "sow", "boar", "piglet", "ewe", "ram", "lamb", "hen", "cockerel", "chick", "rabdoe", "rabbuck", "rabkitten", "doe", "buck", "fawn", "raccoonsow", "raccoonboar", "raccoonkit", "rat", "ratfemale", "ratbaby", "turkeyhen", "gobblers", "turkeypoult", "mouse", "mousefemale", "mousepups"}
for _, k in ipairs(kinds) do
  try("def " .. k, function()
    local d = AnimalDefinitions.getDef(k)
    local br = d:getBreeds():get(0)
    return "eggsPerDay=" .. tostring(d.eggsPerDay) .. " woolType=" .. tostring(br.woolType) .. " maxWool=" .. tostring(br.maxWool)
  end)
end
local def = HutchDefinitions.hutchs["hutchhen"]
local hutch
try("hutch", function()
  local sq = cell:getGridSquare(bx + 4, by + 4, 0)
  hutch = IsoHutch.new(sq, true, def.baseSprite, def, nil)
  return tostring(hutch)
end)
local function animal(kind, x, y)
  local d = AnimalDefinitions.getDef(kind)
  return addAnimal(cell, x, y, 0, kind, d:getBreeds():get(0))
end
try("hen inside 1", function() local a = animal("hen", bx + 4, by + 4); a:getData():setPreferredHutchPosition(1); hutch:addAnimalInside(a); return "ok" end)
try("hen inside 2", function() local a = animal("hen", bx + 4, by + 4); a:getData():setPreferredHutchPosition(2); hutch:addAnimalInside(a); return "ok" end)
try("cockerel inside", function() local a = animal("cockerel", bx + 4, by + 4); a:getData():setPreferredHutchPosition(3); hutch:addAnimalInside(a); return "ok" end)
try("hen nest box", function() local a = animal("hen", bx + 4, by + 4); hutch:addAnimalInNestBox(a); return "ok" end)
try("hen nest box 2", function() local a = animal("hen", bx + 4, by + 4); hutch:addAnimalInNestBox(a); return "ok" end)
try("hutch counts", function() return "animals=" .. tostring(hutch:getAnimalInside():size()) end)
ctx.tick(60)
ctx.emit({tag = "done"})

-- SandboxOptions:set and option:parse/setValueFromObject with Lua values of each type, on a fresh options object.
-- Lines: R (label, ok, result text, value after).
local emit = ...
local function s(v) if v == nil then return "<nil>" end return (tostring(v):gsub("[\t\r\n]", " ")) end
local o = SandboxOptions.new()
local function try(name, value)
  local function cur()
    local opt = o:getOptionByName(name)
    return opt and opt:getValueAsString() or "<no option>"
  end
  local before = cur()
  local ok, err = pcall(function() o:set(name, value) end)
  emit("R\tset " .. name .. " " .. type(value) .. ":" .. s(value) .. "\t" .. tostring(ok) .. "\t" .. (ok and "" or s(err):sub(1, 90)) .. "\tbefore=" .. before .. "\tafter=" .. cur())
  local opt = o:getOptionByName(name)
  if opt then opt:resetToDefault() end
end
for _, v in ipairs({0, 1, 2, true, false, "true", "TRUE", "1", "0", "yes", "", "2"}) do try("ZombieVoronoiNoise", v) end
-- default of ZombieVoronoiNoise is true
for _, v in ipairs({3.7, -1, 4, "4", "4.9", "abc", true, 0, 7}) do try("Zombies", v) end
for _, v in ipairs({0.5, "1.5", 9, -1, true, "x"}) do try("FoodLootNew", v) end
for _, v in ipairs({"abc", 12, true, ""}) do try("LootItemRemovalList", v) end
try("NoSuchOption", 1)
try("Zombies", nil)
try("ZombieLore.Speed", 2)
emit("R\tgetOptionByName unknown\t" .. s(o:getOptionByName("Nope")))
emit("R\tcopyValuesFrom / newCopy")
local c = o:newCopy()
emit("R\tnewCopy count\t" .. c:getNumOptions())
o:set("Zombies", 1)
local d = SandboxOptions.new()
d:copyValuesFrom(o)
emit("R\tcopyValuesFrom Zombies\t" .. d:getOptionByName("Zombies"):getValueAsString() .. "\tdefault=" .. d:getOptionByName("Zombies"):getDefaultValue())
d:resetToDefault()
emit("R\tresetToDefault Zombies\t" .. d:getOptionByName("Zombies"):getValueAsString())
local opt = d:getOptionByName("Zombies")
emit("R\tisValidString\t" .. s(opt:isValidString("3")) .. " " .. s(opt:isValidString("7")) .. " " .. s(opt:isValidString("3.5")) .. " " .. s(opt:isValidString("x")))
local dopt = d:getOptionByName("FoodLootNew")
emit("R\tisValidString double\t" .. s(dopt:isValidString("3.5")) .. " " .. s(dopt:isValidString("4.5")) .. " " .. s(dopt:isValidString("x")))
local bopt = d:getOptionByName("StarterKit")
emit("R\tisValidString bool\t" .. s(bopt:isValidString("true")) .. " " .. s(bopt:isValidString("YES")) .. " " .. s(bopt:isValidString("1")) .. " " .. s(bopt:isValidString("1.0")))
-- game times derived from start settings
emit("R\tlootItemRemovalListContains")
local l = SandboxOptions.new()
l:set("LootItemRemovalList", "Base.A, Base.B ,Base.C")
emit("R\tlootItemRemovalListContains\t" .. s(l:lootItemRemovalListContains("Base.A")) .. " " .. s(l:lootItemRemovalListContains("Base.B")) .. " " .. s(l:lootItemRemovalListContains("Base.C")) .. " " .. s(l:lootItemRemovalListContains("Base.D")))
emit("done")

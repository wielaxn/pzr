-- Sandbox presets: the effective values after loading each shipped preset on a fresh SandboxOptions, user preset
-- files, preset name validity. Lines: P (preset, option name, value), R (result of a call), L (list), done.
local emit = ...
local function s(v) if v == nil then return "<nil>" end return (tostring(v):gsub("[\t\r\n]", " ")) end
local function dump(label, o)
  local n = o:getNumOptions()
  for i = 0, n - 1 do
    local opt = o:getOptionByIndex(i)
    emit("P\t" .. label .. "\t" .. opt:getName() .. "\t" .. s(opt:getValueAsString()))
  end
end
local function try(label, fn, ...)
  local r = {pcall(fn, ...)}
  local ok = table.remove(r, 1)
  for i = 1, #r do r[i] = s(r[i]) end
  emit("R\t" .. label .. "\t" .. tostring(ok) .. "\t" .. table.concat(r, ","))
end
for _, name in ipairs({"Apocalypse", "Outbreak", "Extinction", "Rising", "SixMonthsLater"}) do
  local o = SandboxOptions.new()
  local ok, res = pcall(function() return o:loadGameFile(name) end)
  emit("R\tloadGameFile " .. name .. "\t" .. tostring(ok) .. "\t" .. s(res))
  dump(name, o)
end
local o = SandboxOptions.new()
try("loadGameFile Nonexistent", function() return o:loadGameFile("ZzNoSuchPreset") end)
try("loadPresetFile ZzNone", function() return o:loadPresetFile("ZzNone") end)
for _, name in ipairs({"Ok", "with space", "a/b", "a\\b", "a:b", "a;b", "a\"b", "a.b", "", "ZzSaved"}) do
  try("isValidPresetName [" .. name .. "]", function() return SandboxOptions.isValidPresetName(name) end)
end
local m = SandboxOptions.new()
m:set("Zombies", 1)
m:set("FoodLootNew", 1.5)
m:set("LootItemRemovalList", "Base.A,Base.B")
try("savePresetFile ZzSaved", function() return m:savePresetFile("ZzSaved") end)
try("savePresetFile bad.name", function() return m:savePresetFile("bad.name") end)
local list = getSandboxPresets()
local t = {}
for i = 0, list:size() - 1 do t[#t+1] = list:get(i) end
emit("L\tpresets\t" .. table.concat(t, ","))
for _, name in ipairs(t) do
  local p = SandboxOptions.new()
  try("loadPresetFile " .. name, function() return p:loadPresetFile(name) end)
  dump("user:" .. name, p)
end
emit("done")

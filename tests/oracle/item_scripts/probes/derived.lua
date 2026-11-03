-- E12/E13 probe: full item lines for the experiment modules, registry ids of every item, and values that need an
-- argument or an instance. Header lines set MODS (table of module names) before this text.
local emit = ...
local sm = getScriptManager()
local all = sm:getAllItems()
local list = {}
for i = 0, all:size() - 1 do
  local it = all:get(i)
  emit("R " .. it:getFullName() .. " " .. tostring(it:getRegistry_id()))
  if MODS[it:getModuleName()] then list[#list + 1] = it end
end
table.sort(list, function(a, b) return a:getFullName() < b:getFullName() end)
emit("found " .. #list)
for i, it in ipairs(list) do
  local ok, line = pcall(PzrItemsDump.itemLine, "explore", i, it, false)
  emit("L " .. tostring(line))
end
local function try(label, fn)
  local ok, v = pcall(fn)
  emit("V " .. label .. " = " .. tostring(ok) .. " " .. tostring(v))
end
for _, name in ipairs(CHECK or {}) do
  try("exists " .. name, function() return sm:getItem(name) ~= nil end)
end
for _, name in ipairs(SOUNDPARAM or {}) do
  local it = sm:getItem(name)
  if it then
    for _, p in ipairs({ "Foo", "Bar", "Baz", "foo" }) do
      try("soundparam " .. name .. " " .. p, function() return it:getSoundParameter(p) end)
    end
  end
end
for _, name in ipairs(INSTANCE or {}) do
  local it = sm:getItem(name)
  if it then
    try("weight before " .. name, function() return it:getActualWeight() end)
    local inv = instanceItem(name)
    try("weight after " .. name, function() return it:getActualWeight() end)
    try("inst weight " .. name, function() return inv:getActualWeight() end)
    try("inst bite " .. name, function() return inv:getBiteDefense() end)
    try("inst scratch " .. name, function() return inv:getScratchDefense() end)
  end
end
for _, name in ipairs(DISPLAY or {}) do
  local it = sm:getItem(name)
  if it then try("display " .. name, function() return it:getDisplayName() end) end
end

-- The client option table as the Core object lists it (the options that are not "fake": 136 of the 157 keys in
-- options.ini). Lines: O (index, name, type, value, default, min, max), done.
local emit = ...
local core = getCore()
local n = core:getOptionCount()
emit("COUNT\t" .. tostring(n))
local function call(o, m, ...) local ok, r = pcall(function(...) return o[m](o, ...) end, ...) if ok then return r end return nil end
local function s(v) if v == nil then return "<nil>" end return (tostring(v):gsub("[\t\r\n]", " ")) end
for i = 0, n - 1 do
  local o = core:getOptionByIndex(i)
  emit(table.concat({"O", i, s(call(o, "getName")), s(call(o, "getType")), s(call(o, "getValueAsString")),
    s(call(o, "getDefaultValue")), s(call(o, "getMin")), s(call(o, "getMax")), s(call(o, "getNumValues")),
    s(call(o, "getTooltip"))}, "\t"))
end
local mt = getmetatable(core:getOptionByIndex(0))
local names = {}
local src = (type(mt) == "table" and type(mt.__index) == "table") and mt.__index or mt
for k in pairs(src) do names[#names+1] = tostring(k) end
table.sort(names)
emit("M\tfirstOption\t" .. table.concat(names, " "))
emit("done")

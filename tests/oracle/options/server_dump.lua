-- Dump every server option: one "S" line per option, tab separated, in the game's own order.
local emit = ...
local so = getServerOptions()
local n = so:getNumOptions()
emit("COUNT\t" .. tostring(n))
local function call(o, m, ...)
  local ok, r = pcall(function(...) return o[m](o, ...) end, ...)
  if ok then return r end
  return nil
end
local function s(v)
  if v == nil then return "<nil>" end
  return (tostring(v):gsub("[\t\r\n]", " "))
end
for i = 0, n - 1 do
  local o = so:getOptionByIndex(i)
  local f = {"S", i}
  f[#f+1] = s(call(o, "getName"))
  f[#f+1] = s(call(o, "getType"))
  f[#f+1] = s(call(o, "getValueAsString"))
  f[#f+1] = s(call(o, "getDefaultValue"))
  f[#f+1] = s(call(o, "getMin"))
  f[#f+1] = s(call(o, "getMax"))
  f[#f+1] = s(call(o, "getNumValues"))
  f[#f+1] = s(call(o, "getTooltip"))
  emit(table.concat(f, "\t"))
end
local pub = so:getPublicOptions()
local t = {}
for i = 0, pub:size() - 1 do t[#t+1] = pub:get(i) end
emit("PUBLIC\t" .. #t .. "\t" .. table.concat(t, ","))
emit("maxPlayers\t" .. tostring(so:getMaxPlayers()))
emit("done")

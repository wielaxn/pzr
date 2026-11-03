-- What Lua can read of the client options on the server: every zero-argument getter of the Core object whose
-- name contains "Option", with its value. Lines: C (name, value), M (method list), done.
local emit = ...
local core = getCore()
local mt = getmetatable(core)
local names = {}
local src = (type(mt) == "table" and type(mt.__index) == "table") and mt.__index or mt
for k in pairs(src) do names[#names+1] = tostring(k) end
table.sort(names)
emit("M\tCore\t" .. table.concat(names, " "))
local function s(v) if v == nil then return "<nil>" end return (tostring(v):gsub("[\t\r\n]", " ")) end
for _, k in ipairs(names) do
  if k:find("^getOption") or k:find("^is") or k:find("^get[A-Z]") and (k:find("Zoom") or k:find("Language") or k:find("Volume")) then
    local ok, r = pcall(function() return core[k](core) end)
    if ok and (type(r) == "number" or type(r) == "string" or type(r) == "boolean" or r == nil) then
      emit("C\t" .. k .. "\t" .. type(r) .. "\t" .. s(r))
    end
  end
end
emit("done")

-- V14: install/uninstall tables of parts as the API shows them; canInstallPart / canUninstallPart with tools, recipes and skill levels; mass update.
local ctx = ...
local VL = loadstring(table.concat(ctx.read_lines("vlib.lua"), "\n"))()
local bot = ctx.player()
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({label = label, ok = ok, v = (type(v) == "number" or type(v) == "boolean") and v or tostring(v)})
  return ok, v
end
local veh = VL.spawn(ctx, "Base.CarNormal")
ctx.tick(2)
local function dumpTable(t, depth)
  if type(t) ~= "table" then return tostring(t) end
  local keys = {}
  for k in pairs(t) do keys[#keys + 1] = k end
  table.sort(keys, function(a, b) return tostring(a) < tostring(b) end)
  local out = {}
  for _, k in ipairs(keys) do out[#out + 1] = tostring(k) .. "=" .. (depth > 0 and dumpTable(t[k], depth - 1) or tostring(t[k])) end
  return "{" .. table.concat(out, ";") .. "}"
end
local seen = {}
for i = 0, veh:getPartCount() - 1 do
  local p = veh:getPartByIndex(i)
  local ins, un = p:getTable("install"), p:getTable("uninstall")
  ctx.emit({kind = "tables", id = p:getId(), install = ins and dumpTable(ins, 3) or "", uninstall = un and dumpTable(un, 3) or "", repair = p:getTable("repair") and "yes" or ""})
end
-- mass update
local tb = veh:getPartById("TruckBed"):getItemContainer()
local m0 = veh:getMass()
for i = 1, 5 do tb:AddItem(instanceItem("Base.Axe")) end
try("mass before update", function() return veh:getMass() end)
try("updateTotalMass", function() veh:updateTotalMass() return veh:getMass() end)
try("mass again", function() return veh:getMass() .. " vs " .. m0 end)
try("remove axes", function() local items = tb:getItems() for i = items:size() - 1, 0, -1 do if items:get(i):getFullType() == "Base.Axe" then tb:Remove(items:get(i)) end end veh:updateTotalMass() return veh:getMass() end)

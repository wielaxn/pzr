-- V32: hot-wiring: the call takes a skill number; outcome (hot-wired, broken, neither) by that number, many attempts each.
local ctx = ...
local VL = loadstring(table.concat(ctx.read_lines("vlib.lua"), "\n"))()
local veh = VL.spawn(ctx, "Base.CarNormal")
ctx.tick(2)
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({label = label, ok = ok, v = (type(v) == "number" or type(v) == "boolean") and v or tostring(v)})
  return ok, v
end
try("tryHotwire 0 args", function() return veh:tryHotwire() end)
for lvl = 0, 10 do
  local res = {ok = 0, broken = 0, none = 0, ret_true = 0, ret_false = 0, ret_nil = 0}
  for i = 1, 300 do
    veh:setHotwired(false) veh:setHotwiredBroken(false)
    local ok, r = pcall(function() return veh:tryHotwire(lvl) end)
    if r == true then res.ret_true = res.ret_true + 1 elseif r == false then res.ret_false = res.ret_false + 1 else res.ret_nil = res.ret_nil + 1 end
    if veh:isHotwired() then res.ok = res.ok + 1 elseif veh:isHotwiredBroken() then res.broken = res.broken + 1 else res.none = res.none + 1 end
  end
  res.kind = "hot" res.level = lvl
  ctx.emit(res)
end
-- also a hot-wired start without key (already measured), and the cheat call
try("cheatHotwire", function() veh:setHotwired(false) veh:cheatHotwire(true, false) return tostring(veh:isHotwired()) .. "," .. tostring(veh:isHotwiredBroken()) end)

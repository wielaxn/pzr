-- c19: why the two gas masks deviate: the mask carries a filter (drainable); look at its state and run head wounds at set filter levels, and with other items given the mask's keys
local _ok, _err = pcall(function()
local p = newp(3)
local bd = p:getBodyDamage()
local z = IsoZombie.new(cell) z:setX(bot:getX() + 4) z:setY(bot:getY()) z:setZ(0)
for _, f in ipairs({"Base.Hat_GasMask", "Base.Hat_ImprovisedGasMask", "Base.Hat_HockeyHelmet"}) do
  local t = {}
  for k = 1, 6 do
    local it = instanceItem(f)
    local row = {}
    row.cls = tostring(it)
    pcall(function() row.uses = it:getCurrentUsesFloat() end)
    pcall(function() row.delta = it:getUseDelta() end)
    pcall(function() row.cond = it:getCondition() end)
    pcall(function() row.head = it:getHeadCondition() end)
    pcall(function() row.headmax = it:getHeadConditionMax() end)
    pcall(function() row.hashead = tostring(it:hasHeadCondition()) end)
    pcall(function() row.drain = tostring(instanceof(it, "DrainableComboItem")) end)
    t[#t + 1] = row
  end
  ctx.emit({kind = "maskstate", full = f, rows = t})
end
local function kinds(bp)
  local k = ""
  if bp:bitten() then k = k .. "B" end
  if bp:scratched() then k = k .. "S" end
  if bp:isCut() then k = k .. "C" end
  return k
end
local function run(tag, full, N, setup)
  local h, wear_cnt, cond = {}, 0, {}
  for n = 1, N do
    bd:RestoreToFullHealth(); p:clearWornItems()
    local it = wear(p, full)
    if setup then setup(it) end
    local c0 = it:getCondition()
    bd:AddRandomDamageFromZombie(z, "", 8)
    local k = kinds(bd:getBodyPart(BodyPartType.Head))
    if k == "" then k = "none" end
    local e = h[k] or {n = 0, c = 0}
    e.n = e.n + 1
    if it:getCondition() < c0 then e.c = e.c + 1 end
    h[k] = e
  end
  local out = {}
  for k, e in pairs(h) do out[#out + 1] = k .. ":" .. e.n .. "/" .. e.c end
  ctx.emit({kind = "maskhit", tag = tag, full = full, N = N, res = table.concat(out, " ")})
end
for _, lvl in ipairs({0, 0.25, 0.5, 0.75, 1.0}) do
  run("filter " .. lvl, "Base.Hat_GasMask", 3000, function(it) it:setCurrentUsesFloat(lvl) end)
end
for _, lvl in ipairs({0, 0.5, 1.0}) do
  run("filter " .. lvl, "Base.Hat_ImprovisedGasMask", 3000, function(it) it:setCurrentUsesFloat(lvl) end)
end
run("default", "Base.Hat_GasMask", 3000, nil)
run("maxcond 10", "Base.Hat_GasMask", 3000, function(it) it:setConditionMax(10); it:setCondition(10) end)
ctx.emit({kind = "done"})
end)
if not _ok then ctx.emit({kind = "probe_error", file = "c19", err = tostring(_err)}) end

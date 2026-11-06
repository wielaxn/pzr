-- c20: bisect the gas-mask deviation by setting data values by hand on the mask and on an ordinary head item (the hockey helmet), 3,000 head wounds per configuration
local _ok, _err = pcall(function()
local p = newp(3)
local bd = p:getBodyDamage()
local z = IsoZombie.new(cell) z:setX(bot:getX() + 4) z:setY(bot:getY()) z:setZ(0)
local function kinds(bp)
  local k = ""
  if bp:bitten() then k = k .. "B" end
  if bp:scratched() then k = k .. "S" end
  if bp:isCut() then k = k .. "C" end
  return k
end
local function run(tag, full, setup, N, loc)
  local h = {}
  local d1, d2
  for n = 1, N or 3000 do
    bd:RestoreToFullHealth(); p:clearWornItems()
    local it
    if loc then it = instanceItem(full); p:getInventory():AddItem(it); p:setWornItem(loc, it) else it = wear(p, full) end
    if setup then setup(it) end
    if n == 1 then d1, d2 = p:getBodyPartClothingDefense(8, true, false), p:getBodyPartClothingDefense(8, false, false) end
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
  ctx.emit({kind = "maskkey", tag = tag, full = full, def = d1 .. "|" .. d2, res = table.concat(out, " ")})
end
local M, H = "Base.Hat_GasMask", "Base.Hat_HockeyHelmet"
local function many(fns) return function(it) for _, f in ipairs(fns) do f(it) end end end
local sets = {
  ctf0 = function(it) it:setChanceToFall(0) end,
  ctf5 = function(it) it:setChanceToFall(5) end,
  ctf20 = function(it) it:setChanceToFall(20) end,
  ctf100 = function(it) it:setChanceToFall(100) end,
  ins0 = function(it) it:setInsulation(0) end,
  ins75 = function(it) it:setInsulation(0.75) end,
  wr0 = function(it) it:setWaterResistance(0) end,
  wr1 = function(it) it:setWaterResistance(1) end,
  wind0 = function(it) it:setWindresistance(0) end,
  wind6 = function(it) it:setWindresistance(0.6) end,
  lc10 = function(it) it:setConditionLowerChance(10) end,
  lc2 = function(it) it:setConditionLowerChance(2) end,
  cm3 = function(it) it:setConditionMax(3); it:setCondition(3) end,
  cm10 = function(it) it:setConditionMax(10); it:setCondition(10) end,
}
run("mask", M, nil)
for _, k in ipairs({"ctf0", "ins0", "wr0", "wind0", "lc10", "cm10"}) do run("mask+" .. k, M, sets[k]) end
run("mask+all helmet values", M, many({sets.ctf0, sets.ins0, sets.wr0, sets.wind0, sets.lc10, sets.cm10}))
run("helmet", H, nil)
for _, k in ipairs({"ctf5", "ctf20", "ctf100", "ins75", "wr1", "wind6", "lc2", "cm3"}) do run("helmet+" .. k, H, sets[k]) end
run("helmet+defense 30/50", H, function(it) it:setBiteDefense(30); it:setScratchDefense(50) end)
run("helmet+all mask values", H, many({function(it) it:setBiteDefense(30); it:setScratchDefense(50) end, sets.ctf5, sets.ins75, sets.wr1, sets.wind6, sets.lc2, sets.cm3}))
local locH, locM = instanceItem(H):getBodyLocation(), instanceItem(M):getBodyLocation()
run("mask worn at the helmet location", M, nil, 3000, locH)
run("helmet worn at the mask location", H, nil, 3000, locM)
run("balaclava", "Base.Hat_BalaclavaFull", nil)
run("balaclava worn at the mask location of the gas mask", "Base.Hat_BalaclavaFull", nil, 3000, locM)
ctx.emit({kind = "done"})
end)
if not _ok then ctx.emit({kind = "probe_error", file = "c20", err = tostring(_err)}) end

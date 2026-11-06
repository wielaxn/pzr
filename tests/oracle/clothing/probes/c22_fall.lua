-- c22: what happens to an item with a chance to fall when a wound reaches its part: is it still worn afterwards, did it reach the floor, and was it holed or worn down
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
local function run(tag, full, ctf, part, N)
  local h = {}
  local sq = p:getCurrentSquare()
  for n = 1, N do
    bd:RestoreToFullHealth(); p:clearWornItems()
    local it = wear(p, full)
    if ctf then it:setChanceToFall(ctf) end
    local c0, h0 = it:getCondition(), it:getHolesNumber()
    local nfloor0 = sq and sq:getWorldObjects():size() or -1
    bd:AddRandomDamageFromZombie(z, "", part)
    local k = kinds(bd:getBodyPart(BodyPartType.FromIndex(part)))
    local worn = p:isEquippedClothing(it)
    local inv = p:getInventory():contains(it)
    local nfloor = sq and sq:getWorldObjects():size() or -1
    local key = (k == "" and "stopped" or "wounded") .. "|worn=" .. tostring(worn) .. "|inv=" .. tostring(inv) .. "|floor+" .. (nfloor - nfloor0) .. "|cond" .. (it:getCondition() - c0) .. "|holes" .. (it:getHolesNumber() - h0)
    h[key] = (h[key] or 0) + 1
    if sq then local wo = sq:getWorldObjects() for i = wo:size() - 1, 0, -1 do pcall(function() sq:removeWorldObject(wo:get(i)) end) end end
  end
  local out = {}
  for k, v in pairs(h) do out[#out + 1] = k .. "=" .. v end
  table.sort(out)
  ctx.emit({kind = "fall", tag = tag, full = full, ctf = ctf or -1, part = part, res = table.concat(out, "  ")})
end
for _, c in ipairs({0, 5, 20}) do
  run("helmet head", "Base.Hat_HockeyHelmet", c, 8, 2000)
  run("gorget neck", "Base.Gorget_Rag", c, 9, 2000)
  run("gloves hand", "Base.Gloves_LeatherGlovesBrown", c, 0, 2000)
  run("jacket torso", "Base.Jacket_Leather", c, 6, 2000)
  run("shirt torso (no defense)", "Base.Tshirt_Sport", c, 6, 1000)
end
ctx.emit({kind = "done"})
end)
if not _ok then ctx.emit({kind = "probe_error", file = "c22", err = tostring(_err)}) end

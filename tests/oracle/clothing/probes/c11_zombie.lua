-- c11: clothing on zombies: what a spawned zombie wears, its defence per part, the sandbox options that scale it, and the damage a hit does
local _ok, _err = pcall(function()
local x, y = bot:getX(), bot:getY()
local function spawn(outfit, dx)
  local z = IsoZombie.new(cell)
  z:setX(x + dx); z:setY(y + 2); z:setZ(0)
  z:dressInNamedOutfit(outfit)
  return z
end
local function defs(z, bite)
  local t = {}
  for i = 0, 17 do
    local v = z:getBodyPartClothingDefense(i, bite, false)
    if v ~= 0 then t[#t + 1] = i .. ":" .. string.format("%.6g", v) end
  end
  return table.concat(t, ",")
end
local function worn(z)
  local t = {}
  local wi = z:getWornItems()
  for i = 0, wi:size() - 1 do t[#t + 1] = wi:getItemByIndex(i):getFullType() .. "(" .. wi:getItemByIndex(i):getCondition() .. ")" end
  return table.concat(t, ",")
end
local zs = {}
for k, outfit in ipairs({"Police", "Generic01", "ArmyCamoGreen", "Fireman", "Biker", "Ranger"}) do
  local z = spawn(outfit, k * 2)
  if z then zs[#zs + 1] = z; ctx.emit({kind = "zworn", outfit = outfit, worn = worn(z), bite = defs(z, true), scr = defs(z, false)}) else ctx.emit({kind = "nozombie", outfit = outfit}) end
end
for _, v in ipairs({0, 1, 2, 3, 4, 5}) do
  pcall(function() opt("ZombiesArmorFactor", v) end)
  for i, z in ipairs(zs) do
    ctx.emit({kind = "zopt", opt = "ZombiesArmorFactor", v = v, z = i, bite = defs(z, true)})
  end
end
local names = {}
pcall(function() for i = 0, so:getNumOptions() - 1 do local o = so:getOptionByIndex(i) local n = o:getName() if n:find("Zombie") and (n:find("Armor") or n:find("Defense") or n:find("Defence")) then names[#names + 1] = n .. "=" .. tostring(o:getValue()) end end end)
ctx.emit({kind = "zoptions", v = table.concat(names, " ")})
-- damage to a zombie in armour: a weapon hit on a zombie at health 1
local q = newp(8, 0)
local bat = instanceItem("Base.BaseballBat")
q:setPrimaryHandItem(bat)
for _, cfg in ipairs({{}, {"Base.Jacket_Leather"}, {"Base.Cuirass_Metal", "Base.Hat_HockeyHelmet", "Base.ThighProtective_R"}}) do
  local zz = IsoZombie.new(cell); zz:setX(x + 5); zz:setY(y + 2); zz:setZ(0)
  zz:clearWornItems()
  for _, f in ipairs(cfg) do local it = instanceItem(f) zz:getInventory():AddItem(it) zz:setWornItem(it:getBodyLocation(), it) end
  local lost, n = 0, 40
  local res = {}
  for k = 1, n do
    zz:setHealth(1.0)
    local ok, err = pcall(function() zz:Hit(bat, q, 1.0, false, 1.0) end)
    if not ok and k == 1 then ctx.emit({kind = "zhiterr", err = tostring(err)}) end
    res[#res + 1] = string.format("%.3g", zz:getHealth())
  end
  ctx.emit({kind = "zhit", worn = table.concat(cfg, ","), healths = table.concat(res, " ")})
end
end)
if not _ok then ctx.emit({kind = "probe_error", file = "c11", err = tostring(_err)}) end

-- DANGER-PROBE-1 exploration 3 (server): which worn items make a zombie unable to bite.
local function g(o, n, ...)
  local a = {...}
  local ok, v = pcall(function() return o[n](o, unpack(a)) end)
  if ok then return v end
  return "E:" .. tostring(v):sub(1, 80)
end
local all = getAllItems()
local locs = {}
for i = 0, all:size() - 1 do
  local it = all:get(i)
  local bl = g(it, "getBodyLocation")
  if type(bl) == "string" or true then
    local s = tostring(bl)
    if s:lower():find("mask") then locs[s] = (locs[s] or "") .. " " .. tostring(it:getName()) end
  end
end
for k, v in pairs(locs) do ctx.emit({kind = "loc", loc = k, items = v:sub(1, 600)}) end
local p = newp()
local bd = p:getBodyDamage()
local z = IsoZombie.new(getCell()) z:setZ(0)
z:setX(p:getX() - 1.5) z:setY(p:getY())
p:setForwardDirection(Vector2.new(1, 0))
local function bites(N)
  local b = 0
  for i = 1, N do
    bd:RestoreToFullHealth()
    bd:AddRandomDamageFromZombie(z, "", -1)
    for j = 0, 16 do if bd:getBodyPart(BodyPartType.FromIndex(j)):bitten() then b = b + 1 break end end
    if i % 25 == 0 then breathe() end
  end
  return b
end
ctx.emit({kind = "bites", tag = "none", b = bites(400)})
for _, name in ipairs({"Base.Hat_DustMask", "Base.Hat_SurgicalMask", "Base.Hat_BalaclavaFull", "Base.Hat_BandanaMask", "Base.Hat_BandanaMaskTINT", "Base.Hat_GasMask", "Base.Hat_RespiratorMask", "Base.Glasses_SafetyGoggles", "Base.Hat_WeldingMask", "Base.Hat_HockeyMask", "Base.Hat_SurgicalMask_Blue"}) do
  local item = instanceItem(name)
  if item then
    local loc = item:getBodyLocation()
    z:getWornItems():clear()
    local ok, e = pcall(function() z:setWornItem(loc, item) end)
    ctx.emit({kind = "mask", name = name, loc = tostring(loc), setok = ok, e = tostring(e):sub(1, 60), worn = z:getWornItems():size(), b = bites(400)})
  else
    ctx.emit({kind = "mask", name = name, missing = true})
  end
end
ctx.emit({kind = "end"})

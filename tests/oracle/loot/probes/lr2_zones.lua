-- lr2: which zone types let loot respawn happen (registered zones laid over town containers; readback of the zone type decides which containers count).
local function opt(n) return so:getOptionByName(n) end
local function rd(f) local ok, v = pcall(f); if ok then return v end return "ERR" end
local RADIUS = 45
local wa0 = gt:getWorldAgeHours()
local ZTYPES = {"TownZone", "TownZones", "TrailerPark", "Forest", "DeepForest", "Farm", "Vegitation", "Nav", "ForagingNav", "ParkingStall", "Ranch", "Unknown"}
local conts = {}
for x = px - RADIUS, px + RADIUS do for y = py - RADIUS, py + RADIUS do
  local sq = cell:getGridSquare(x, y, 0)
  if sq then
    local objs = sq:getObjects()
    for i = 0, objs:size() - 1 do
      local o = objs:get(i)
      local okc, n = pcall(function() return o:getContainerCount() end)
      if okc and n and n > 0 and o:getContainer() ~= nil then
        local on = rd(function() return o:getObjectName() end)
        if on ~= "DeadBody" and on ~= "Thumpable" and on ~= "Compost" then
          for c = 0, n - 1 do conts[#conts + 1] = {cont=o:getContainerByIndex(c), x=x, y=y, sq=sq, obj=o} end
        end
      end
    end
  end
end end
table.sort(conts, function(a, b) if a.x ~= b.x then return a.x < b.x end return a.y < b.y end)
ctx.emit({kind="lr2_found", n=#conts, bot={px, py}})
-- lay one zone type per band of consecutive containers: a zone covering exactly the band's bounding box rows
local band = math.floor(#conts / #ZTYPES)
local meta = getWorld():getMetaGrid()
for k, zt in ipairs(ZTYPES) do
  local lo, hi = (k - 1) * band + 1, (k == #ZTYPES) and #conts or k * band
  local minx, maxx, miny, maxy = 1e9, -1e9, 1e9, -1e9
  for i = lo, hi do local c = conts[i]; minx = math.min(minx, c.x); maxx = math.max(maxx, c.x); miny = math.min(miny, c.y); maxy = math.max(maxy, c.y) end
  for i = lo, hi do conts[i].band = zt end
  local ok, err = pcall(function() return meta:registerZone("pzr_lr2_" .. zt, zt, minx, miny, 0, maxx - minx + 1, maxy - miny + 1) end)
  ctx.emit({kind="lr2_zone", zt=zt, ok=ok, err=ok and nil or tostring(err), box={minx, miny, maxx, maxy}, n=hi - lo + 1})
end
local rb = {}
for i, c in ipairs(conts) do
  local z = rd(function() return c.sq:getZone() end)
  c.rtype = (z ~= "ERR" and z ~= nil) and rd(function() return z:getType() end) or "none"
  c.rname = (z ~= "ERR" and z ~= nil) and rd(function() return z:getName() end) or "none"
  rb[#rb + 1] = {band=c.band, zone=c.rtype, zname=c.rname}
end
ctx.emit({kind="lr2_readback", rows=rb})
local function clear(cont) local items = cont:getItems(); for k = items:size() - 1, 0, -1 do cont:Remove(items:get(k)) end end
opt("HoursForLootRespawn"):setValue(0)
setWorldAge(300)
for _, c in ipairs(conts) do clear(c.cont); c.cont:setHasBeenLooted(true); c.cont:setExplored(true) end
opt("HoursForLootRespawn"):setValue(24)
ctx.tick(30)
local out = {}
for i, c in ipairs(conts) do out[#out + 1] = {band=c.band, zone=c.rtype, n=c.cont:getItems():size(), lo=c.cont:isHasBeenLooted()} end
ctx.emit({kind="lr2_result", wa=gt:getWorldAgeHours(), rows=out})
opt("HoursForLootRespawn"):setValue(0)
setWorldAge(wa0)
ctx.emit({kind="lr2_done"})

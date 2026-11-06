-- S5b: butcher hook, animal track, mannequins with real script names, a second set of mannequin poses; then the server saves on quit.
local ctx = ...
local p = ctx.player()
local cell = getCell()
local bx, by = math.floor(p:getX()), math.floor(p:getY())
ctx.emit({tag = "bot", x = bx, y = by, z = p:getZ()})
local function try(label, fn) local ok, v = pcall(fn) ctx.emit({label = label, ok = ok, v = tostring(v)}) return ok and v or nil end
try("butcher hook", function() local s = cell:getGridSquare(bx + 1, by + 4, 0); local o = IsoButcherHook.new(s); s:AddTileObject(o); return tostring(o) end)
try("animal track", function()
  local s = cell:getGridSquare(bx + 2, by + 4, 0)
  local t = AnimalTracks.new()
  local o = IsoAnimalTrack.new(s, "animal_tracks_01_0", t)
  return tostring(o)
end)
local scripts = {}
try("scripts", function()
  local l = getScriptManager():getAllMannequinScripts()
  for i = 0, l:size() - 1 do scripts[#scripts + 1] = {l:get(i):getName(), l:get(i):isFemale()} end
  return #scripts
end)
local mq = {}
for i, e in ipairs(scripts) do
  try("mannequin " .. e[1], function()
    local s = cell:getGridSquare(bx + (i % 10) + 1, by - 6 - math.floor(i / 10) * 2, 0)
    local m = IsoMannequin.new(cell, s, getSprite(e[2] and "location_shop_mall_01_65" or "location_shop_mall_01_68"))
    s:AddSpecialObject(m)
    m:setMannequinScriptName(e[1])
    mq[#mq + 1] = m
    return tostring(m:getMannequinScriptName()) .. " skel=" .. tostring(m:isSkeleton()) .. " zombie=" .. tostring(m:isZombie()) .. " pose=" .. tostring(m:getPose())
  end)
end
try("rotate", function()
  local dirs = {IsoDirections.N, IsoDirections.W, IsoDirections.S, IsoDirections.E, IsoDirections.NW, IsoDirections.SE}
  for i, d in ipairs(dirs) do mq[i]:rotate(d) end
  return "ok"
end)
ctx.tick(60)
ctx.emit({tag = "done"})

-- st3: road ("vehicle") stories run directly on a registered Nav zone laid over a street, the vehicles, zombies, corpses and ground items they leave. Needs --sandbox Zombies=3.
-- Our own harness code. Four reps per story at up to six street sites; vehicles and zombies are removed after each rep.
local function rd(f) local ok, v = pcall(f); if ok then return v end return nil end
local meta = getWorld():getMetaGrid()
local list = getWorld():getRandomizedVehicleStoryList()
ctx.tick(30)
local function floorName(sq) return rd(function() return sq:getFloor():getSprite():getName() end) or "" end
local sites = {}
for x = px - 90, px + 90, 3 do for y = py - 90, py + 90, 3 do
  local sq = cell:getGridSquare(x, y, 0)
  if sq and floorName(sq):find("blends_street") then
    local far = true
    for _, s in ipairs(sites) do if math.abs(s.x - x) < 40 and math.abs(s.y - y) < 40 then far = false end end
    if far and #sites < 6 then sites[#sites + 1] = {x=x, y=y, floor=floorName(sq)} end
  end
end end
ctx.emit({kind="st3_sites", n=#sites, bot={px, py}, sites=sites})
local dbgDone = false
local function vehiclesNear(cx, cy, r)
  local out, seen = {}, {}
  for x = cx - r, cx + r do for y = cy - r, cy + r do
    local sq = cell:getGridSquare(x, y, 0)
    if sq then
      local ok, v = pcall(function() return sq:getVehicleContainer() end)
      if ok and v then
        local key = tostring(v)
        if not seen[key] then seen[key] = true; out[#out + 1] = v end
      end
    end
  end end
  return out
end
local function scanBox(cx, cy, r)
  local zeds, bodies, items = 0, 0, {}
  for x = cx - r, cx + r do for y = cy - r, cy + r do
    local sq = cell:getGridSquare(x, y, 0)
    if sq then
      bodies = bodies + sq:getStaticMovingObjects():size()
      local mo = sq:getMovingObjects()
      for i = 0, mo:size() - 1 do if instanceof(mo:get(i), "IsoZombie") then zeds = zeds + 1 end end
      local wo = sq:getWorldObjects()
      for k = 0, wo:size() - 1 do local t = rd(function() return wo:get(k):getItem():getFullType() end) or "?"; items[t] = (items[t] or 0) + 1 end
    end
  end end
  return zeds, bodies, items
end
local function clearBox(cx, cy, r)
  for _, v in ipairs(vehiclesNear(cx, cy, r)) do pcall(function() v:permanentlyRemove() end) end
  for x = cx - r, cx + r do for y = cy - r, cy + r do
    local sq = cell:getGridSquare(x, y, 0)
    if sq then
      pcall(function() sq:removeAllWorldObjects() end)
      pcall(function() local so_ = sq:getStaticMovingObjects(); for i = so_:size() - 1, 0, -1 do sq:removeCorpse(so_:get(i), false) end end)
      pcall(function() local mo = sq:getMovingObjects(); for i = mo:size() - 1, 0, -1 do local m = mo:get(i); if instanceof(m, "IsoZombie") then m:removeFromWorld(); m:removeFromSquare() end end end)
    end
  end end
end
local REPS = 4
for i = 0, list:size() - 1 do
  local story = list:get(i)
  local name = rd(function() return story:getName() end)
  for rep = 1, REPS do
    local s = sites[((i + rep - 1) % math.max(1, #sites)) + 1]
    if not s then break end
    if i == 0 and rep == 1 then ctx.emit({kind="st3_step", n=1}) end
    clearBox(s.x, s.y, 30)
    if i == 0 and rep == 1 then ctx.emit({kind="st3_step", n=2}) end
    local zone = rd(function() return cell:getGridSquare(s.x, s.y, 0):getZone() end)
    if i == 0 and rep == 1 then ctx.emit({kind="st3_step", n=3, zone=tostring(zone)}) end
    local chunk = cell:getGridSquare(s.x, s.y, 0):getChunk()
    if i == 0 and rep == 1 then ctx.emit({kind="st3_step", n=4}) end
    local ztype = zone and rd(function() return zone:getType() end)
    local valid = zone and rd(function() return story:isValid(zone, chunk, false) end)
    local dbg = rd(function() return story:getDebugLine() end)
    local ok, err = false, "nozone"
    if zone then ok, err = pcall(function() story:randomizeVehicleStory(zone, chunk) end) end
    ctx.tick(5)
    local vs = vehiclesNear(s.x, s.y, 30)
    local vrows = {}
    for _, v in ipairs(vs) do vrows[#vrows + 1] = {script=rd(function() return v:getScriptName() end), x=math.floor(v:getX() - s.x), y=math.floor(v:getY() - s.y), dir=rd(function() return v:getDir():toString() end)} end
    local zeds, bodies, items = scanBox(s.x, s.y, 30)
    ctx.emit({kind="st3_rep", story=name, idx=i, rep=rep, site=s, valid=valid, ztype=ztype, dbg=dbg, ok=ok, err=(not ok) and tostring(err) or nil, vehicles=vrows, zombies=zeds, corpses=bodies, items=items})
    clearBox(s.x, s.y, 30)
  end
end
ctx.emit({kind="st3_done"})

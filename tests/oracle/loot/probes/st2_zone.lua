-- st2: what each zone story spawns, by running it directly on a registered ZoneStory zone at a clear site (picked square set by script).
-- Needs --sandbox Zombies=3 (with Zombies=6 no zombie is made). Four reps per story. Our own harness code.
local function rd(f) local ok, v = pcall(f); if ok then return v end return nil end
local meta = getWorld():getMetaGrid()
local list = getWorld():getRandomizedZoneList()
-- sites: centres of clear 26x26 squares around the bot (free, outdoor, non-water squares share >= 0.8), non-overlapping, up to 24
local function clearShare(cx, cy, r)
  local ok, tot = 0, 0
  for x = cx - r, cx + r, 2 do for y = cy - r, cy + r, 2 do
    tot = tot + 1
    local sq = cell:getGridSquare(x, y, 0)
    if sq and sq:isFree(false) and sq:isOutside() and not sq:isWaterSquare() then ok = ok + 1 end
  end end
  return ok / tot
end
local sites = {}
for cx = px - 70, px + 70, 14 do for cy = py - 70, py + 70, 14 do
  local sq = cell:getGridSquare(cx, cy, 0)
  if sq then
    local far = true
    for _, s in ipairs(sites) do if math.abs(s.x - cx) < 28 and math.abs(s.y - cy) < 28 then far = false end end
    if far and clearShare(cx, cy, 13) >= 0.8 then sites[#sites + 1] = {x=cx, y=cy} end
  end
end end
ctx.emit({kind="st2_sites", n=#sites, bot={px, py}, sites=sites})
local function boxScan(cx, cy, r)
  local objs, items, corpses, zeds = {}, {}, 0, 0
  for x = cx - r, cx + r do for y = cy - r, cy + r do
    local sq = cell:getGridSquare(x, y, 0)
    if sq then
      local os = sq:getObjects()
      for i = 0, os:size() - 1 do
        local n = rd(function() return os:get(i):getSprite():getName() end) or "?"
        objs[n] = (objs[n] or 0) + 1
      end
      local wo = sq:getWorldObjects()
      for i = 0, wo:size() - 1 do
        local t = rd(function() return wo:get(i):getItem():getFullType() end) or "?"
        items[t] = (items[t] or 0) + 1
      end
      local so_ = sq:getStaticMovingObjects()
      corpses = corpses + so_:size()
      local mo = sq:getMovingObjects()
      for i = 0, mo:size() - 1 do
        local m = mo:get(i)
        if instanceof(m, "IsoZombie") then zeds = zeds + 1 end
      end
    end
  end end
  return objs, items, corpses, zeds
end
local function clearBox(cx, cy, r)
  for x = cx - r, cx + r do for y = cy - r, cy + r do
    local sq = cell:getGridSquare(x, y, 0)
    if sq then
      pcall(function() sq:removeAllWorldObjects() end)
      pcall(function() local so_ = sq:getStaticMovingObjects(); for i = so_:size() - 1, 0, -1 do sq:removeCorpse(so_:get(i), false) end end)
      pcall(function()
        local mo = sq:getMovingObjects()
        for i = mo:size() - 1, 0, -1 do local m = mo:get(i); if instanceof(m, "IsoZombie") then m:removeFromWorld(); m:removeFromSquare() end end
      end)
    end
  end end
end
local REPS = 4
local R = 24
for i = 0, list:size() - 1 do
  local story = list:get(i)
  local name = rd(function() return story:getName() end)
  for rep = 1, REPS do
    local s = sites[((i * REPS + rep - 1) % #sites) + 1]
    if not s then break end
    clearBox(s.x, s.y, R)
    local ob, _, _, _ = boxScan(s.x, s.y, R)
    local zone = rd(function() return meta:registerZone("pzr_st2_" .. i .. "_" .. rep, "ZoneStory", s.x - 15, s.y - 15, 0, 30, 30) end)
    local ok, err = false, "nozone"
    if zone then
      zone:setPickedXForZoneStory(s.x); zone:setPickedYForZoneStory(s.y)
      ok, err = pcall(function() story:randomizeZoneStory(zone) end)
    end
    local oa, ia, corpses, zeds = boxScan(s.x, s.y, R)
    local added = {}
    for n, c in pairs(oa) do local d = c - (ob[n] or 0); if d > 0 then added[n] = d end end
    ctx.emit({kind="st2_rep", story=name, idx=i, rep=rep, site=s, ok=ok, err=(not ok) and tostring(err) or nil, objs=added, items=ia, corpses=corpses, zombies=zeds})
    clearBox(s.x, s.y, R)
    if zone then pcall(function() meta:removeZone(zone) end) end
  end
end
ctx.emit({kind="st2_done"})

-- shared helpers of the fire / power / fluid probes (first file of every session; the others are joined after it)
local ctx = ...
local cell = getCell()
local gt = getGameTime()
local so = getSandboxOptions()
local bot = ctx.player()
local px, py = math.floor(bot:getX()), math.floor(bot:getY())
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({kind = "try", label = label, ok = ok, v = (type(v) == "number" or type(v) == "boolean") and v or tostring(v)})
  return ok, v
end
local function opt(name, v) so:getOptionByName(name):setValue(v) end
local function optget(name) return so:getOptionByName(name):getValue() end
-- world age in hours -> nights and hour of day (the hours before 07:00 belong to the day before the counter's next step)
local function setclock(age)
  local n = math.floor(age / 24)
  local h = age - 24 * n + 7
  if h >= 24 then h = h - 24 end
  gt:setNightsSurvived(n); gt:setTimeOfDay(h)
end
local function floorname(sq)
  local f = sq:getFloor()
  if not f then return "nofloor" end
  local ok, n = pcall(function() return f:getSprite():getName() end)
  return ok and tostring(n) or "?"
end
local function objnames(sq)
  local t, objs = {}, sq:getObjects()
  for i = 0, objs:size() - 1 do
    local o = objs:get(i)
    local ok, n = pcall(function() return o:getSprite() and o:getSprite():getName() or "nosprite" end)
    t[#t + 1] = tostring(o:getObjectName()) .. ":" .. (ok and tostring(n) or "?")
  end
  return table.concat(t, "|")
end
-- squares around the bot: lists of free outdoor squares and indoor squares, nearest first
local OUT, INN = {}, {}
for r = 2, 45 do
  for dx = -r, r do for dy = -r, r do
    if math.max(math.abs(dx), math.abs(dy)) == r then
      local sq = cell:getGridSquare(px + dx, py + dy, 0)
      if sq and sq:isFree(false) then
        if sq:isOutside() and not sq:isInARoom() and #OUT < 400 then OUT[#OUT + 1] = sq end
        if sq:isInARoom() and #INN < 200 then INN[#INN + 1] = sq end
      end
    end
  end end
end
local function make(sprite, sq)
  local o
  local ok, e = pcall(function() o = IsoObject.getNew(sq, sprite, nil, false) end)
  if not o then ok, e = pcall(function() o = IsoObject.new(cell, sq, sprite) end) end
  if o then pcall(function() sq:AddSpecialObject(o) end) end
  return o, ok, e
end
ctx.emit({kind = "lib", out = #OUT, inn = #INN, bot = px .. "," .. py})

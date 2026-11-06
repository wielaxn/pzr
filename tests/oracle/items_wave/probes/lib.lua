-- shared helpers of the items-wave probes (joined in front of each probe by run.sh; our own harness code, not game material)
local ctx = ...
local bot = ctx.player()
local cell = getCell()
local gt = getGameTime()
local so = getSandboxOptions()
local px, py = math.floor(bot:getX()), math.floor(bot:getY())
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({kind="try", label=label, ok=ok, v=(type(v) == "number" or type(v) == "boolean") and v or tostring(v)})
  return ok, v
end
-- world age in hours <-> (nights survived, hour of day): age = 24 n + (h - 7) for h >= 7, 24 n + h + 17 before 07:00
local function setWorldAge(age)
  local n = math.floor(age / 24)
  local r = age - 24 * n
  local h = (r < 17) and (r + 7) or (r - 17)
  gt:setNightsSurvived(n)
  gt:setTimeOfDay(h)
  return gt:getWorldAgeHours()
end
local function jumpHours(hours) return setWorldAge(gt:getWorldAgeHours() + hours) end
local function findContainers(wanted, radius)
  local found = {}
  radius = radius or 40
  for x = px - radius, px + radius do for y = py - radius, py + radius do
    local sq = cell:getGridSquare(x, y, 0)
    if sq then
      local objs = sq:getObjects()
      for i = 0, objs:size() - 1 do
        local o = objs:get(i)
        for c = 0, o:getContainerCount() - 1 do
          local cont = o:getContainerByIndex(c)
          local t = cont:getType()
          if wanted[t] and not found[t] then found[t] = {cont=cont, obj=o, sq=sq} end
        end
      end
    end
  end end
  return found
end
local function freeSquare(outside)
  for x = px - 12, px + 12 do for y = py - 12, py + 12 do
    local s = cell:getGridSquare(x, y, 0)
    if s and s:isFree(false) and (s:isOutside() == outside) then return s end
  end end
end

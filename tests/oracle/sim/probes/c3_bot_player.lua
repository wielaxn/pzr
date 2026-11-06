-- C3: with a bot connected, what does the server-side player object do?
local ctx = ...
local function try(label, fn)
  local ok, v = pcall(fn)
  ctx.emit({label = label, ok = ok, v = tostring(v)})
  return ok, v
end
local gt = getGameTime()
local p = ctx.player()
try("player", function() return tostring(p) end)
try("pos", function() return p:getX() .. "," .. p:getY() .. "," .. p:getZ() end)
try("isLocal", function() return tostring(p:isLocalPlayer()) end)
try("username", function() return p:getUsername() end)
local st = p:getStats()
local function snap(tag)
  ctx.emit({tag = tag, tick = ctx.ticks(), ms = ctx.ms(), tod = gt:getTimeOfDay(), H = st:get(CharacterStat.HUNGER), T = st:get(CharacterStat.THIRST),
            F = st:get(CharacterStat.FATIGUE), B = st:get(CharacterStat.BOREDOM), E = st:get(CharacterStat.ENDURANCE), S = st:get(CharacterStat.STRESS)})
end
snap("t0")
ctx.tick(100)
snap("t100")
ctx.tick(200)
snap("t300")
try("square", function() return tostring(p:getCurrentSquare()) end)
try("inv", function() return tostring(p:getInventory()) .. " items=" .. p:getInventory():getItems():size() end)
-- Lua-created player at the same place
local desc = SurvivorFactory.CreateSurvivor()
local q
try("new player at bot", function() q = IsoPlayer.new(getCell(), desc, p:getX() + 2, p:getY(), 0) return tostring(q) end)
if q then
  try("q square", function() return tostring(q:getCurrentSquare()) end)
  local qs = q:getStats()
  qs:set(CharacterStat.HUNGER, 0.5)
  local function snapq(tag) ctx.emit({tag = tag, H = qs:get(CharacterStat.HUNGER), T = qs:get(CharacterStat.THIRST), F = qs:get(CharacterStat.FATIGUE), B = qs:get(CharacterStat.BOREDOM)}) end
  snapq("q0")
  for i = 1, 50 do q:update() end
  snapq("q after 50 q:update")
  ctx.tick(50)
  snapq("q after 50 ticks")
  try("q in world list", function() return tostring(getCell():getObjectList():contains(q)) end)
  try("q addToWorld", function() q:addToWorld() return "ok" end)
  ctx.tick(50)
  snapq("q after addToWorld + 50 ticks")
end

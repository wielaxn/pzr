-- shared helpers of the trait-effect probes (spec writer, Track C output; oracle only). Joined before the probe by tools/oracle/sim.py (--script lib.lua --script tN.lua).
-- Everything here is a plain Lua API call on a script-made player (spec/sim/oracle-capabilities.md O6).
TR = {}
local ctx = ...
local cell = getCell()
local gt = getGameTime()
TR.ctx = ctx
TR.bot = ctx.player()
function TR.setm(m) gt:setMultiplier(1.0) gt:setMultiplier(m / gt:getMultiplier()) end
function TR.row(t) ctx.emit(t) end
function TR.try(label, fn)
  local ok, e = pcall(fn)
  if not ok then ctx.emit({kind = "err", label = label, err = tostring(e):sub(1, 200)}) end
  return ok, e
end
function TR.g(o, n, ...)
  local a = {...}
  local ok, v = pcall(function() return o[n](o, unpack(a)) end)
  if ok then return v end
  return "E:" .. tostring(v):sub(1, 60)
end
-- a free square inside a room within 30 squares of the bot, and one outside any room (spec/sim/oracle-capabilities L8)
local function find(room)
  local bot = TR.bot
  for r = 1, 30 do for dx = -r, r do for dy = -r, r do
    if math.max(math.abs(dx), math.abs(dy)) == r then
      local s = cell:getGridSquare(math.floor(bot:getX()) + dx, math.floor(bot:getY()) + dy, 0)
      if s and s:isFree(false) and (s:isInARoom() == room) then return s end
    end end end end
end
TR.indoor, TR.outdoor = find(true), find(false)
function TR.newp(room)
  local s = (room and TR.indoor) or TR.outdoor
  return IsoPlayer.new(cell, SurvivorFactory.CreateSurvivor(), s:getX() + 0.5, s:getY() + 0.5, 0)
end
function TR.traits()
  local defs = CharacterTraitDefinition.getTraits()
  local out = {}
  for i = 0, defs:size() - 1 do out[#out + 1] = defs:get(i):getType() end
  return out
end
function TR.give(p, list)
  for _, t in ipairs(list) do p:getCharacterTraits():add(t) end
  return p
end
function TR.stat(p, n) return p:getStats():get(CharacterStat[n]) end
function TR.name(t) return (tostring(t):gsub("^base:", "")) end
TR.T = {}
for _, t in ipairs(TR.traits()) do TR.T[TR.name(t)] = t end
function TR.set(...)
  local list = {}
  for _, n in ipairs({...}) do list[#list + 1] = assert(TR.T[n], "no trait " .. n) end
  return list
end

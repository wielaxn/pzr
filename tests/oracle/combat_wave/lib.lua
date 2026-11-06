-- shared helpers of the combat-wave probes (spec writer, Track C; oracle only)
-- usage in a queue block: dofile is not available, so the block text begins with this file's text (see tests/oracle/combat_wave/q.py)
PW = PW or {}
function PW.g(o, n, ...) local a = {...} local ok2, v = pcall(function() return o[n](o, unpack(a)) end) return ok2 and v or ("ERR " .. tostring(v)) end
function PW.bot() return getOnlinePlayers():get(0) end
function PW.player(dx, dy)
  local bot = PW.bot()
  return IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), bot:getX() + (dx or 1), bot:getY() + (dy or 1), 0)
end
function PW.zombie(dx, dy, health)
  local bot = PW.bot()
  local z = IsoZombie.new(getCell())
  z:setX(bot:getX() + (dx or 2)) z:setY(bot:getY() + (dy or 1)) z:setZ(0)
  z:setHealth(health or 100)
  return z
end
function PW.hist(tab, key) tab[key] = (tab[key] or 0) + 1 end
function PW.dump(emit, tab)
  local keys = {}
  for k in pairs(tab) do keys[#keys + 1] = k end
  table.sort(keys)
  for _, k in ipairs(keys) do emit(k .. "  n=" .. tab[k]) end
end

-- state vector of a zombie after a hit: names of zero-argument readers (class D) in a fixed order
PW.ZSTATE = {"getHealth","getUnbalancedLevel","isStaggerBack","isKnockedDown","isOnFloor","isDead","getHitTime","getHitForce","getLastHitPart","getStaggerTimeMod","isCriticalHit","getHitReaction","isCrawling","isFakeDead","getHitFromAngle","isAlwaysKnockedDown","isBumpStaggered","isCloseKilled","getLastHitCount"}
function PW.zstate(z, names)
  local t = {}
  for _, n in ipairs(names or PW.ZSTATE) do
    local ok2, v = pcall(function() return z[n](z) end)
    if type(v) == "number" then v = string.format("%.6g", v) end
    t[#t+1] = n:gsub("^get",""):gsub("^is","") .. "=" .. tostring(ok2 and v or "ERR")
  end
  return table.concat(t, " ")
end

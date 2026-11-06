-- library for s3 and s6 (joined before the main script by sim.py): the differential battery.
-- original s3 header: what each of the 97 traits changes on a script-made player: every scalar zero-argument getter of the player and four
-- of its parts (before and after updates), the stats and moodle levels after updates, and the experience factor of every perk.
-- Output: one line per trait with the names whose value differs from a trait-less player.
local ctx = ...
local gt = getGameTime()
local function setm(m) gt:setMultiplier(1.0) gt:setMultiplier(m / gt:getMultiplier()) end
local p0 = ctx.player()
local function newp() return IsoPlayer.new(getCell(), SurvivorFactory.CreateSurvivor(), p0:getX() + 3, p0:getY(), 0) end
local UPDATES = BAT_UPDATES or 20
local SKIP = { getClass = true, hashCode = true, getID = true, getOnlineID = true, getPlayerNum = true, getObjectName = true, getName = true,
  getForname = true, getSurname = true, getFullName = true, getDisplayName = true, getUsername = true, getTimestamp = true, getLastUpdateTime = true }
local function metaOf(obj) local ok, mt = pcall(getmetatable, obj) if ok and type(mt) == "table" and type(mt.__index) == "table" then return mt end end
local function candidate_names(obj)
  local mt, names = metaOf(obj), {}
  if not mt then return names end
  for k, v in pairs(mt.__index) do
    if type(k) == "string" and type(v) == "function" and not SKIP[k] and (string.find(k, "^get") or string.find(k, "^is") or string.find(k, "^can") or string.find(k, "^has")) then names[#names + 1] = k end
  end
  table.sort(names)
  return names, mt.__index
end
local PARTS = {
  player = function(p) return p end, traits = function(p) return p:getCharacterTraits() end, nutrition = function(p) return p:getNutrition() end,
  body = function(p) return p:getBodyDamage() end, stats = function(p) return p:getStats() end,
}
local PART_ORDER = { "player", "traits", "nutrition", "body", "stats" }
local part_names, part_fn = {}, {}
local function scalar_snapshot(p)
  local out = {}
  for _, part in ipairs(PART_ORDER) do
    local obj = PARTS[part](p)
    if not part_names[part] then part_names[part], part_fn[part] = candidate_names(obj) end
    local fn = part_fn[part]
    for _, n in ipairs(part_names[part]) do
      local ok, v = pcall(fn[n], obj)
      if ok then local tv = type(v) if tv == "number" or tv == "boolean" or tv == "string" then out[part .. "." .. n] = v end end
    end
  end
  return out
end
local STATS = {}
for _, n in ipairs({ "ANGER","BOREDOM","DISCOMFORT","ENDURANCE","FATIGUE","FITNESS","FOOD_SICKNESS","HUNGER","IDLENESS","INTOXICATION","MORALE","NICOTINE_WITHDRAWAL","PAIN","PANIC","POISON","SANITY","SICKNESS","STRESS","TEMPERATURE","THIRST","UNHAPPINESS","WETNESS","ZOMBIE_FEVER","ZOMBIE_INFECTION" }) do STATS[#STATS + 1] = n end
local MOODLES = { "ENDURANCE","TIRED","HUNGRY","PANIC","SICK","BORED","UNHAPPY","BLEEDING","WET","HAS_A_COLD","ANGRY","STRESS","THIRST","INJURED","PAIN","HEAVY_LOAD","DRUNK","DEAD","ZOMBIE","FOOD_EATEN","HYPERTHERMIA","HYPOTHERMIA","WINDCHILL","CANT_SPRINT" }
local function state_snapshot(p)
  local out = {}
  local s = p:getStats()
  for _, n in ipairs(STATS) do local ok, v = pcall(function() return s:get(CharacterStat[n]) end) if ok then out["stat." .. n] = v end end
  local m = p:getMoodles()
  for _, n in ipairs(MOODLES) do local ok, v = pcall(function() return m:getMoodleLevel(MoodleType[n]) end) if ok then out["moodle." .. n] = v end end
  out["maxWeight"] = p:getMaxWeight()
  return out
end
local function merge(a, b) for k, v in pairs(b) do a[k] = v end return a end
local function full_snapshot(p, updates)
  setm(BAT_MULT or 1.0)
  local before = scalar_snapshot(p)
  for _ = 1, updates do p:update() end
  local after = merge(scalar_snapshot(p), state_snapshot(p))
  local t = {}
  for k, v in pairs(before) do t["0:" .. k] = v end
  for k, v in pairs(after) do t["N:" .. k] = v end
  return t
end
-- unstable names: values differ between two trait-less players
BAT = { newp = newp, full_snapshot = full_snapshot, UPDATES = UPDATES }
local base1, base2 = full_snapshot(newp(), UPDATES), full_snapshot(newp(), UPDATES)
local stable, nstable = {}, 0
for k, v in pairs(base1) do if base2[k] == v then stable[k] = true nstable = nstable + 1 end end
ctx.emit({kind = "baseline", stable = nstable, total = 0})
local base_ref = full_snapshot(newp(), UPDATES)
BAT.stable, BAT.base_ref = stable, base_ref
function BAT.diff(snap)
  local diffs = {}
  for k, v in pairs(snap) do
    if stable[k] and base_ref[k] ~= v then
      local bv = base_ref[k]
      if not (type(v) == "number" and type(bv) == "number" and math.abs(v - bv) < 1e-12) then diffs[#diffs + 1] = k .. "=" .. tostring(v) .. "(" .. tostring(bv) .. ")" end
    end
  end
  table.sort(diffs)
  return table.concat(diffs, " ")
end
